use super::*;
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons};

#[derive(Clone, Debug)]
pub(super) struct Started {
    ssh: RemoteProfile,
    name: String,
}

fn command(name: &str) -> String {
    format!(
        r#"vm={}
state=$(VBoxManage showvminfo "$vm" --machinereadable) || exit 1
case "$(printf '%s\n' "$state" | sed -n 's/^VMState="\([^"]*\)"$/\1/p')" in
running) echo running ;;
poweroff|saved) VBoxManage startvm "$vm" --type headless >/dev/null && echo started ;;
*) exit 2 ;;
esac"#,
        quote_posix_shell(name)
    )
}

pub(super) fn run(ssh: &RemoteProfile, script: &str) -> Result<String, String> {
    let output = transport(ssh, script)
        .stdin(Stdio::null())
        .output()
        .map_err(|_| "err.vm")?;
    if !output.status.success() {
        return Err("err.vm".into());
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

pub(super) fn transport(ssh: &RemoteProfile, script: &str) -> Command {
    let mut cmd = Command::new("/usr/bin/ssh");
    cmd.args([
        "-T",
        "-x",
        "-oBatchMode=yes",
        "-oStrictHostKeyChecking=yes",
        "-oClearAllForwardings=yes",
        "-oConnectTimeout=10",
        "-oServerAliveInterval=10",
        "-oServerAliveCountMax=2",
        "-p",
    ])
    .arg(ssh.ssh_port.to_string())
    .arg("--")
    .arg(ssh_target(ssh))
    .arg(script);
    cmd
}

pub(super) fn validate(p: &RemoteProfile) -> Result<(), String> {
    let name = p.vm_name.trim();
    if !p.vm_ssh.is_empty()
        && matches!(
            p.protocol,
            Protocol::Rdp | Protocol::Vrde | Protocol::Rustdesk | Protocol::Vnc
        )
        && (name.is_empty()
            || name.starts_with('-')
            || name.chars().any(char::is_control)
            || p.vm_wait > 600)
    {
        return Err("err.vmConfig".into());
    }
    Ok(())
}

pub(super) fn prepare(mut p: RemoteProfile) -> Result<RemoteProfile, String> {
    if p.vm_ssh.is_empty() {
        return Ok(p);
    }
    validate(&p)?;
    let ssh = read_profiles()?
        .into_iter()
        .find(|s| s.id == p.vm_ssh && s.protocol == Protocol::Ssh)
        .ok_or("err.vmConfig")?;
    validate_profile(&ssh)?;
    let name = p.vm_name.trim().to_owned();
    match run(&ssh, &command(&name))?.lines().last() {
        Some("running") => (),
        Some("started") => {
            if p.vm_stop {
                p.started = Some(Arc::new(Started { ssh, name }))
            }
            if p.protocol != Protocol::Rustdesk || p.vm_console.is_empty() {
                std::thread::sleep(Duration::from_secs(p.vm_wait.into()));
            }
        }
        _ => return Err("err.vm".into()),
    }
    Ok(p)
}

pub(super) fn finish(app: &tauri::AppHandle, started: Option<Arc<Started>>) {
    let Some(vm) = started else { return };
    let app = app.clone();
    std::thread::spawn(move || {
        let question=format!("{} @ {}\nAlle Sitzungen beendet? VM herunterfahren?\nAll sessions finished? Shut down VM?",vm.name,ssh_target(&vm.ssh));
        if app
            .dialog()
            .message(question)
            .buttons(MessageDialogButtons::YesNo)
            .blocking_show()
            && run(
                &vm.ssh,
                &format!(
                    "VBoxManage controlvm {} acpipowerbutton",
                    quote_posix_shell(&vm.name)
                ),
            )
            .is_err()
        {
            app.dialog()
                .message("ACPI-Anfrage fehlgeschlagen / ACPI request failed")
                .blocking_show();
        }
    });
}

#[test]
fn simulated_host() {
    for (state, want) in [
        ("running", "running"),
        ("poweroff", "started"),
        ("saved", "started"),
        ("paused", ""),
    ] {
        let script = format!(
            r#"VBoxManage() {{
[ "$2" = "Pop!' OS" ] || exit 3
case "$1" in
showvminfo) echo 'VMState="{}"' ;;
startvm) [ "$3 $4" = "--type headless" ] ;;
esac
}}
{}"#,
            state,
            command("Pop!' OS")
        );
        let out = Command::new("sh").args(["-c", &script]).output().unwrap();
        assert_eq!(out.status.success(), !want.is_empty());
        assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), want);
    }
}

pub(super) fn ready(guest: &RemoteProfile) -> bool {
    port_ready(&guest.host, guest.ssh_port)
}

pub(super) fn port_ready(host: &str, port: u16) -> bool {
    use std::net::{TcpStream, ToSocketAddrs};
    (host.trim().trim_matches(['[', ']']), port)
        .to_socket_addrs()
        .is_ok_and(|mut addresses| {
            addresses.any(|address| {
                TcpStream::connect_timeout(&address, Duration::from_millis(800)).is_ok()
            })
        })
}

pub(super) fn unlock(app: &tauri::AppHandle, p: RemoteProfile) -> Result<RemoteProfile, String> {
    if p.vm_ssh.is_empty() || p.vm_console.is_empty() {
        return prepare(p);
    }
    let profiles = read_profiles()?;
    let find = |id: &str, protocol: Protocol| -> Result<&RemoteProfile, String> {
        let target = profiles
            .iter()
            .find(|s| s.id == id && s.protocol == protocol)
            .ok_or("err.vmConsole")?;
        validate_profile(target)?;
        Ok(target)
    };
    let mut console = find(&p.vm_console, Protocol::Rdp).or_else(|_|find(&p.vm_console, Protocol::Vrde))?.clone();
    console.clipboard = false;
    console.shared_folders.clear();
    console.share_guest.clear();
    console.smartcard = false;
    console.printer = false;
    console.microphone = false;
    console.audio = false;
    console.video = false;
    console.auto_reconnect = false;
    let guest = if p.vm_guest.is_empty() {
        None
    } else {
        if p.vm_guest == p.vm_ssh {
            return Err("err.vmConsole".into());
        }
        Some(find(&p.vm_guest, Protocol::Ssh)?)
    };
    let sessions = app.state::<Sessions>();
    sessions.claim(&console.id).map_err(|_| "err.vmBusy")?;
    let result = (|| {
        let p = prepare(p)?;
        if !guest.is_some_and(ready) {
            spawn_session(app, &console, false, Some(guest))?;
            std::thread::sleep(Duration::from_secs(p.vm_wait.into()));
        }
        Ok(p)
    })();
    sessions.release(&console.id);
    result
}

pub(super) fn wait_console(
    child: &mut std::process::Child,
    guest: Option<&RemoteProfile>,
) -> Result<(), String> {
    let deadline = std::time::Instant::now() + Duration::from_secs(900);
    loop {
        match child.try_wait() {
            Ok(Some(exit)) => {
                return if guest.is_none() && exit.success() {
                    Ok(())
                } else {
                    Err("err.vmClosed".into())
                }
            }
            Err(_) => return Err("err.vmClosed".into()),
            Ok(None) => (),
        }
        if guest.is_some_and(ready) {
            child.kill().map_err(|_| "err.vmClosed")?;
            child.wait().map_err(|_| "err.vmClosed")?;
            return Ok(());
        }
        if std::time::Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            return Err("err.vmClosed".into());
        }
        std::thread::sleep(Duration::from_secs(1));
    }
}
