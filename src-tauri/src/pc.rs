//! Optional physical PC startup for RustDesk. The passphrase never belongs to RemoteProfile.
use super::*;
use std::net::{Ipv4Addr, UdpSocket};

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub(super) struct Settings {
    pub(super) mac: String,
    broadcast: String,
    direct: bool,
    system: String,
    unlock: String,
    delay: u16,
}

fn packet(mac: &str) -> Result<[u8; 102], String> {
    let bytes = mac
        .trim()
        .split([':', '-'])
        .map(|s| {
            if s.len() != 2 || !s.bytes().all(|c| c.is_ascii_hexdigit()) {
                return Err("err.wol");
            }
            u8::from_str_radix(s, 16).map_err(|_| "err.wol")
        })
        .collect::<Result<Vec<_>, _>>()?;
    if bytes.len() != 6 || bytes[0] & 1 != 0 || bytes == [0; 6] {
        return Err("err.wol".into());
    }
    let mut data = [255; 102];
    for block in data[6..].chunks_exact_mut(6) {
        block.copy_from_slice(&bytes)
    }
    Ok(data)
}
fn destination(pc: &Settings) -> Result<Ipv4Addr, String> {
    let addr = pc
        .broadcast
        .trim()
        .parse::<Ipv4Addr>()
        .map_err(|_| "err.wol")?;
    if !addr.is_private() && addr != Ipv4Addr::BROADCAST {
        return Err("err.wol".into());
    }
    Ok(addr)
}
pub(super) fn validate(p: &RemoteProfile) -> Result<(), String> {
    let c = &p.pc;
    if matches!(p.protocol, Protocol::Rdp | Protocol::Vnc) {
        if !c.direct {
            return Ok(());
        }
        if !p.vm_ssh.is_empty() || (p.protocol == Protocol::Rdp && p.gateway_enabled) {
            return Err("err.directWake".into());
        }
        packet(&c.mac)?;
        destination(c)?;
        return Ok(());
    }
    if c.mac.is_empty() && c.unlock.is_empty() && c.system.is_empty() {
        return Ok(());
    }
    if !p.vm_ssh.is_empty() || c.system.is_empty() || c.unlock == c.system || c.delay > 600 {
        return Err("err.pcConfig".into());
    }
    if !c.mac.is_empty() {
        packet(&c.mac)?;
        destination(c)?;
    }
    Ok(())
}
fn wake(c: &Settings) -> Result<(), String> {
    let data = packet(&c.mac)?;
    let to = destination(c)?;
    send(&data, (to, 9))
}
fn send(data: &[u8; 102], to: (Ipv4Addr, u16)) -> Result<(), String> {
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).map_err(|_| "err.wol")?;
    socket
        .set_broadcast(true)
        .and_then(|_| socket.send_to(data, to))
        .map_err(|_| "err.wol")?;
    Ok(())
}
fn unlock_command(host: &RemoteProfile) -> Command {
    let mut cmd = Command::new("/usr/bin/ssh");
    cmd.args([
        "-F",
        "/dev/null",
        "-T",
        "-x",
        "-a",
        "-oBatchMode=yes",
        "-oStrictHostKeyChecking=yes",
        "-oClearAllForwardings=yes",
        "-oConnectTimeout=6",
        "-oServerAliveInterval=5",
        "-oServerAliveCountMax=2",
        "-p",
    ])
    .arg(host.ssh_port.to_string())
    .arg("--")
    .arg(ssh_target(host))
    .arg("cryptroot-unlock");
    cmd
}
fn submit(mut cmd: Command, secret: &str) -> Result<(), String> {
    if secret.is_empty() || secret.len() > 4096 || secret.contains(['\n', '\r', '\0']) {
        return Err("err.luks".into());
    }
    let mut child = cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| "err.luks")?;
    let sent = child
        .stdin
        .take()
        .is_some_and(|mut pipe| pipe.write_all(secret.as_bytes()).is_ok());
    for _ in 0..300 {
        match child.try_wait() {
            Ok(Some(s)) if s.success() && sent => return Ok(()),
            Ok(None) if sent => std::thread::sleep(Duration::from_millis(100)),
            _ => break,
        }
    }
    let _ = child.kill();
    let _ = child.wait();
    Err("err.luks".into())
}

fn step(
    profile_id: &str,
    action: &str,
    endpoint: Option<String>,
    passphrase: Option<String>,
) -> Result<&'static str, String> {
    let all = read_profiles()?;
    step_for(&all, profile_id, action, endpoint, passphrase)
}
fn step_for(
    all: &[RemoteProfile],
    profile_id: &str,
    action: &str,
    endpoint: Option<String>,
    passphrase: Option<String>,
) -> Result<&'static str, String> {
    let p = all
        .iter()
        .find(|p| {
            p.id == profile_id
                && matches!(
                    p.protocol,
                    Protocol::Rustdesk | Protocol::Rdp | Protocol::Vnc
                )
        })
        .ok_or("err.pcConfig")?;
    if p.protocol != Protocol::Rustdesk {
        validate_profile(p)?;
        if !p.pc.direct {
            return Err("err.directWake".into());
        }
        let port = if p.protocol == Protocol::Rdp {
            p.rdp_tcp_port
        } else {
            p.vnc_port
        };
        return match action {
            "probe" if vbox::port_ready(&p.host, port) => Ok("ready"),
            "probe" => Ok("waiting"),
            "wake" => {
                wake(&p.pc)?;
                Ok("waiting")
            }
            _ => Err("err.directWake".into()),
        };
    }
    validate(p)?;
    let ssh = |id: &str| -> Result<&RemoteProfile, String> {
        let target = all
            .iter()
            .find(|t| t.id == id && t.protocol == Protocol::Ssh)
            .ok_or("err.pcConfig")?;
        validate_profile(target)?;
        Ok(target)
    };
    let system = ssh(&p.pc.system)?;
    let boot = if p.pc.unlock.is_empty() {
        None
    } else {
        Some(ssh(&p.pc.unlock)?)
    };
    if let Some(b) = boot {
        if b.username.trim().is_empty()
            || b.ssh_port == system.ssh_port && b.host.trim() == system.host.trim()
        {
            return Err("err.pcConfig".into());
        }
    }
    match action {
        "wake" => {
            wake(&p.pc)?;
            Ok("waiting")
        }
        "probe" => {
            if vbox::ready(system)
                && vbox::transport(system, "true")
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status()
                    .is_ok_and(|s| s.success())
            {
                return Ok("ready");
            }
            if boot.is_some_and(vbox::ready) {
                return Ok("locked");
            }
            Ok("waiting")
        }
        "unlock" => {
            let b = boot.ok_or("err.pcConfig")?;
            if endpoint.as_deref() != Some(&format!("{}:{}", ssh_target(b), b.ssh_port)) {
                return Err("err.pcConfig".into());
            }
            submit(unlock_command(b), &passphrase.ok_or("err.luks")?)?;
            Ok("waiting")
        }
        _ => Err("err.pcConfig".into()),
    }
}

#[tauri::command]
pub(super) async fn pc_step(
    window: tauri::WebviewWindow,
    profile_id: String,
    action: String,
    endpoint: Option<String>,
    passphrase: Option<String>,
) -> Result<&'static str, String> {
    if window.label() != "main" {
        return Err("err.pcConfig".into());
    }
    tauri::async_runtime::spawn_blocking(move || step(&profile_id, &action, endpoint, passphrase))
        .await
        .map_err(|_| "err.pcConfig")?
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn live_system_probe() {
        let Ok(name) = std::env::var("REMOTEDESK_TEST_GUEST") else {
            return;
        };
        let mut all = read_profiles().unwrap();
        let mut p = all
            .iter()
            .find(|p| p.name == name && p.protocol == Protocol::Ssh)
            .unwrap()
            .clone();
        p.pc.system = p.id.clone();
        p.id = "test-rustdesk".into();
        p.protocol = Protocol::Rustdesk;
        p.host = "123456789".into();
        p.vm_ssh.clear();
        p.share_guest = p.pc.system.clone();
        p.ssh_folders.push(SharedFolder {
            name: "Share".into(),
            path: "/tmp/Share".into(),
        });
        validate_profile(&p).unwrap();
        all.push(p);
        assert_eq!(
            step_for(&all, "test-rustdesk", "probe", None, None).unwrap(),
            "ready"
        );
        assert!(step_for(&all, "test-rustdesk", "unlock", None, None).is_err());
    }
    #[test]
    fn direct_desktop_probe() {
        let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = server.local_addr().unwrap().port();
        let check =
            |p: &RemoteProfile, op| step_for(std::slice::from_ref(p), &p.id, op, None, None);
        let mut p = crate::tests::profile();
        p.host = "127.0.0.1".into();
        p.pc.mac = "08:00:27:db:aa:ff".into();
        p.pc.broadcast = "192.168.8.255".into();
        p.rdp_tcp_port = port;
        assert!(check(&p, "probe").is_err());
        p.pc.direct = true;
        assert_eq!(check(&p, "probe").unwrap(), "ready");
        assert!(check(&p, "unlock").is_err());
        p.gateway_enabled = true;
        assert!(check(&p, "probe").is_err());
        p.gateway_enabled = false;
        p.protocol = Protocol::Vnc;
        p.vnc_port = port;
        assert_eq!(check(&p, "probe").unwrap(), "ready");
        server.set_nonblocking(true).unwrap();
        while let Ok((socket, _)) = server.accept() {
            drop(socket);
        }
        drop(server);
        // Parallel tests may briefly inherit the listener between fork and exec.
        for _ in 0..40 {
            if check(&p, "probe") == Ok("waiting") {
                break;
            }
            std::thread::sleep(Duration::from_millis(25));
        }
        assert_eq!(check(&p, "probe").unwrap(), "waiting");
        p.vm_ssh = "host".into();
        assert!(validate(&p).is_err());
    }
    #[test]
    fn loopback_datagram() {
        let receiver = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        receiver
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        let data = packet("08:00:27:db:aa:ff").unwrap();
        send(
            &data,
            (Ipv4Addr::LOCALHOST, receiver.local_addr().unwrap().port()),
        )
        .unwrap();
        let mut got = [0; 103];
        assert_eq!(receiver.recv(&mut got).unwrap(), 102);
        assert_eq!(got[..102], data);
    }
    #[test]
    fn magic_packet() {
        let p = packet("08:00:27:db:aa:ff").unwrap();
        assert_eq!(&p[..6], &[255; 6]);
        assert!(p[6..]
            .chunks_exact(6)
            .all(|c| c == [8, 0, 39, 219, 170, 255]));
        for bad in [
            "",
            "00:00:00:00:00:00",
            "ff:ff:ff:ff:ff:ff",
            "01:02:03:04:05:06",
            "xx",
        ] {
            assert!(packet(bad).is_err());
        }
    }
    #[test]
    fn unlock_via_stdin() {
        let mut cmd = Command::new("sh");
        cmd.args(["-c", r#"test "$(cat; printf x)" = 'test $&!x'"#]);
        submit(cmd, "test $&!").unwrap();
        assert!(submit(Command::new("false"), "test").is_err());
        assert!(submit(Command::new("true"), "abc\nxyz").is_err());
    }
}
