//! One SSH stdin stream per desktop session. EOF asks the helper to restore
//! the original mode, including when the local process exits.
use super::*;
use std::io::Write;
use std::sync::mpsc::{channel, RecvTimeoutError, Sender};

pub(super) fn enabled(p: &RemoteProfile) -> bool {
    p.protocol == Protocol::Rustdesk
        && matches!(p.rustdesk_mode, RustDeskMode::Desktop)
        && !p.resize_guest.is_empty()
}

pub(super) fn target(p: &RemoteProfile) -> Result<RemoteProfile, String> {
    if p.resize_guest == p.vm_ssh
        || p.resize_output.len() > 128
        || p.resize_output.chars().any(char::is_control)
    {
        return Err("err.resizeTarget".into());
    }
    let guest = read_profiles()?
        .into_iter()
        .find(|g| g.id == p.resize_guest && g.protocol == Protocol::Ssh)
        .ok_or("err.resizeTarget")?;
    validate_profile(&guest)?;
    Ok(guest)
}

pub(super) fn client() -> Result<Command, String> {
    let path = PathBuf::from("RustDesk.app/Contents/MacOS/RustDesk");
    let bin = std::iter::once(PathBuf::from("/Applications"))
        .chain(dirs::home_dir().map(|p| p.join("Applications")))
        .map(|p| p.join(&path))
        .find(|p| p.is_file())
        .ok_or("err.rustdeskStart")?;
    Ok(Command::new(bin))
}

pub(super) struct Watch(Sender<()>, std::thread::JoinHandle<()>);
impl Watch {
    pub(super) fn stop(self) {
        drop(self.0);
        let _ = self.1.join();
    }
}

pub(super) fn launch(
    guest: RemoteProfile,
    output: String,
    pid: u32,
    notify: impl Fn() + Send + 'static,
) -> Watch {
    let (tx, rx) = channel();
    let thread = std::thread::spawn(move || {
        let script = format!(
            "exec python3 -c {} {}",
            quote_posix_shell(include_str!("wayland_display.py")),
            quote_posix_shell(output.trim())
        );
        let mut ssh: Option<std::process::Child> = None;
        let mut applied = None;
        let mut previous = None;
        let mut settled = 0;
        let mut retries = 0;
        while let Err(RecvTimeoutError::Timeout) = rx.recv_timeout(Duration::from_millis(400)) {
            if let Some(child) = ssh.as_mut() {
                if let Ok(Some(status)) = child.try_wait() {
                    if status.success() {
                        break;
                    }
                    ssh = None;
                    if applied.is_some() || retries >= 3 {
                        notify();
                        break;
                    }
                    retries += 1;
                    settled = -20;
                }
            }
            let size = crate::cosmic_resize::viewport(pid);
            if previous != size {
                previous = size;
                settled = 0;
                continue;
            }
            if size == applied {
                continue;
            }
            let Some((w, h)) = size else { continue };
            settled += 1;
            if settled < 2 {
                continue;
            }
            if ssh.is_none() {
                let Ok(child) = vbox::transport(&guest, &script)
                    .stdin(Stdio::piped())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn()
                else {
                    notify();
                    break;
                };
                ssh = Some(child);
            }
            let Some(input) = ssh.as_mut().and_then(|c| c.stdin.as_mut()) else {
                break;
            };
            if writeln!(input, "{w} {h}").is_err() {
                notify();
                break;
            }
            applied = size;
        }
        if let Some(mut child) = ssh {
            drop(child.stdin.take());
            if !child.wait().is_ok_and(|s| s.success()) {
                notify()
            }
        }
    });
    Watch(tx, thread)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires a running RustDesk session and explicit SSH guest"]
    fn live_rustdesk_resize() {
        let Ok(name) = std::env::var("REMOTEDESK_WAYLAND_GUEST") else {
            return;
        };
        let pid = std::env::var("REMOTEDESK_RUSTDESK_PID")
            .unwrap()
            .parse()
            .unwrap();
        let guest = read_profiles()
            .unwrap()
            .into_iter()
            .find(|g| g.name == name && g.protocol == Protocol::Ssh)
            .unwrap();
        let current = || {
            vbox::run(
                &guest,
                "export WAYLAND_DISPLAY=wayland-1; cosmic-randr list | grep current",
            )
            .unwrap()
        };
        let original = current();
        let watch = launch(guest.clone(), String::new(), pid, || {
            eprintln!("resize helper failed")
        });
        let mut changes = Vec::new();
        for _ in 0..15 {
            std::thread::sleep(Duration::from_secs(1));
            let mode = current();
            if changes.last() != Some(&mode) {
                println!("{:?} {mode}", crate::cosmic_resize::viewport(pid));
                changes.push(mode)
            }
        }
        watch.stop();
        assert_eq!(current(), original);
        assert!(changes.iter().any(|m| m.contains("1600x900")));
        assert!(changes.iter().any(|m| m.contains("1280x800")));
    }
}
