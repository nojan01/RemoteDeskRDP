use super::*;
use std::sync::mpsc::{self, Receiver};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons};

#[derive(Clone, Copy, Default, PartialEq, Debug, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum Target {
    #[default]
    Other,
    Windows,
    Gnome,
    Xrdp,
    Krdp,
}

impl Target {
    pub fn linux(self) -> bool {
        matches!(self, Self::Gnome | Self::Xrdp | Self::Krdp)
    }
}

#[tauri::command]
pub(super) async fn mac_printers() -> Result<Vec<String>, String> {
    tauri::async_runtime::spawn_blocking(printers)
        .await
        .map_err(|_| "cups.error")?
}

fn printers() -> Result<Vec<String>, String> {
    let output = Command::new("/usr/bin/lpstat")
        .env("LC_ALL", "C")
        .arg("-a")
        .output()
        .map_err(|_| "cups.error")?;
    Ok(String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| line.split_whitespace().next().map(str::to_owned))
        .collect())
}

pub(super) fn enabled(p: &RemoteProfile) -> bool {
    p.protocol == Protocol::Rdp && p.rdp_target.linux() && !p.cups_ssh.is_empty()
}

fn bridge(ssh: &RemoteProfile) -> Result<std::process::Child, String> {
    validate_profile(ssh)?;
    let cmd = format!(
        "python3 -u -c {}",
        quote_posix_shell(include_str!("cups_bridge.py"))
    );
    vbox::transport(ssh, &cmd)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| "cups.error".into())
}

fn job(reader: &mut impl Read) -> std::io::Result<Vec<u8>> {
    let mut size = [0; 4];
    reader.read_exact(&mut size)?;
    let n = u32::from_be_bytes(size) as usize;
    if n > 64 * 1024 * 1024 {
        return Err(std::io::ErrorKind::InvalidData.into());
    }
    let mut pdf = vec![0; n];
    reader.read_exact(&mut pdf)?;
    if !pdf.starts_with(b"%PDF-") {
        return Err(std::io::ErrorKind::InvalidData.into());
    }
    Ok(pdf)
}

fn submit(printer: &str, pdf: &[u8], hold: bool) -> std::io::Result<String> {
    let mut cmd = Command::new("/usr/bin/lp");
    cmd.env("LC_ALL", "C")
        .args(["-d", printer, "-t", "RemoteDeskRDP"]);
    if hold {
        cmd.args(["-H", "hold"]);
    }
    let mut lp = cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).spawn()?;
    let result = lp.stdin.take().unwrap().write_all(pdf);
    let output = lp.wait_with_output()?;
    result?;
    if !output.status.success() {
        return Err(std::io::Error::other("CUPS"));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

pub(super) fn serve(
    app: &tauri::AppHandle,
    p: &RemoteProfile,
    stop: &Receiver<()>,
) -> Result<(), String> {
    let printer = &p.mac_printer;
    if !printers()?.contains(printer) {
        return Err("cups.missing".into());
    }
    let ssh = read_profiles()?
        .into_iter()
        .find(|g| {
            g.protocol == Protocol::Ssh
                && g.id == p.cups_ssh
                && g.id != p.vm_ssh
                && !g.username.trim().is_empty()
                && g.username.trim() == p.username.trim()
                && g.host.trim().eq_ignore_ascii_case(p.host.trim())
        })
        .ok_or("cups.target")?;
    let mut child = bridge(&ssh)?;
    let mut out = BufReader::new(child.stdout.take().unwrap());
    let (tx, rx) = mpsc::sync_channel(0);
    let reader = std::thread::spawn(move || {
        let mut line = String::new();
        if Read::by_ref(&mut out)
            .take(128)
            .read_line(&mut line)
            .is_err()
            || !line.ends_with('\n')
            || !line.starts_with("RemoteDeskMAC_")
        {
            return;
        }
        while let Ok(pdf) = job(&mut out) {
            if tx.send(pdf).is_err() {
                break;
            }
        }
    });
    let result = 'session: loop {
        if reverse_share::cancelled(stop, 0) {
            break Ok(());
        }
        match rx.recv_timeout(Duration::from_millis(150)) {
            Err(mpsc::RecvTimeoutError::Timeout) => continue,
            Err(_) => break Err("cups.error".into()),
            Ok(pdf) => {
                let (send, answer) = mpsc::channel();
                app.dialog()
                    .message(format!(
                        "PDF von {} auf {} drucken?\nPrint PDF from {} on {}?\n{} KiB",
                        ssh.host,
                        printer,
                        ssh.host,
                        printer,
                        pdf.len() / 1024
                    ))
                    .buttons(MessageDialogButtons::YesNo)
                    .show(move |ok| {
                        let _ = send.send(ok);
                    });
                loop {
                    if reverse_share::cancelled(stop, 100) {
                        break 'session Ok(());
                    }
                    match answer.try_recv() {
                        Ok(true) => {
                            if submit(printer, &pdf, false).is_err() {
                                let _ = app.emit_to(
                                    "main",
                                    "share-failed",
                                    SessionFailed {
                                        id: p.id.clone(),
                                        message: "cups.error".into(),
                                    },
                                );
                            }
                            break;
                        }
                        Err(mpsc::TryRecvError::Empty) => continue,
                        _ => break,
                    }
                }
            }
        }
    };
    drop(rx);
    drop(child.stdin.take());
    for _ in 0..50 {
        if child.try_wait().ok().flatten().is_some() {
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    let _ = child.kill();
    let _ = child.wait();
    let _ = reader.join();
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn target_switches_filter_device_flags() {
        let mut p = crate::tests::profile();
        p.microphone = true;
        p.video = true;
        p.printer = true;
        p.smartcard = true;
        p.admin_session = true;
        p.cups_ssh = "guest".into();
        p.rdp_target = Target::Gnome;
        assert_eq!(validate_profile(&p).unwrap_err(), "cups.missing");
        p.mac_printer = "Test".into();
        for t in [
            Target::Other,
            Target::Windows,
            Target::Xrdp,
            Target::Gnome,
            Target::Krdp,
        ] {
            p.rdp_target = t;
            let args = rdp_arguments(&p, Backend::Sdl).unwrap();
            for a in ["/video", "/printer", "/smartcard", "+admin"] {
                assert_eq!(args.iter().any(|v| v == a), !t.linux());
            }
            assert_eq!(args.contains(&"/microphone".to_owned()), t != Target::Krdp);
            assert_eq!(enabled(&p), t.linux());
        }
        p.protocol = Protocol::Vrde;
        assert!(!enabled(&p));
    }
    #[test]
    fn reject_bad_frames() {
        for data in [
            &b"\xff\xff\xff\xff"[..],
            b"\x00\x00\x00\x03bad",
            b"\x00\x00\x00\x07%PDF-",
        ] {
            assert!(job(&mut &data[..]).is_err());
        }
    }
    #[test]
    #[ignore = "Uses a held local print job and a temporary Debian CUPS queue"]
    fn live_cups() {
        let name = std::env::var("RDP_TEST_SSH").unwrap();
        let printer = std::env::var("RDP_TEST_PRINTER").unwrap();
        assert!(printers().unwrap().contains(&printer));
        let ssh = read_profiles()
            .unwrap()
            .into_iter()
            .find(|p| p.name == name && p.protocol == Protocol::Ssh)
            .unwrap();
        let mut child = bridge(&ssh).unwrap();
        let mut reader = BufReader::new(child.stdout.take().unwrap());
        let mut line = String::new();
        reader.read_line(&mut line).unwrap();
        let q = line.trim();
        assert!(
            q.starts_with("RemoteDeskMAC_")
                && q.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
        );
        assert!(vbox::transport(
            &ssh,
            &format!("lp -d {q} /usr/share/cups/data/default-testpage.pdf")
        )
        .status()
        .unwrap()
        .success());
        let data = job(&mut reader).unwrap();
        drop(child.stdin.take());
        assert!(child.wait().unwrap().success());
        assert!(
            vbox::transport(&ssh, &format!("! lpstat -p {q} >/dev/null 2>&1"))
                .status()
                .unwrap()
                .success()
        );
        let jobs = || {
            Command::new("/usr/bin/lpstat")
                .args(["-l", "-o", &printer])
                .output()
                .unwrap()
        };
        let before = jobs();
        assert!(before.status.success() && before.stdout.is_empty());
        submit(&printer, &data, true).unwrap();
        let status = jobs();
        let listing = String::from_utf8_lossy(&status.stdout);
        assert!(listing.contains("job-hold-until-specified"));
        let id = listing.split_whitespace().next().unwrap();
        assert!(id.starts_with(&format!("{printer}-")));
        assert!(Command::new("/usr/bin/cancel")
            .arg(id)
            .status()
            .unwrap()
            .success());
        assert!(jobs().stdout.is_empty());
        eprintln!("{} byte PDF received, held job {id} cancelled", data.len());
    }
}
