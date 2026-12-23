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

fn run(ssh: &RemoteProfile, script: &str) -> Result<String, String> {
    let output = Command::new("/usr/bin/ssh")
        .args([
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
        .arg(script)
        .stdin(Stdio::null())
        .output()
        .map_err(|_| "err.vm")?;
    if !output.status.success() {
        return Err("err.vm".into());
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

pub(super) fn validate(p: &RemoteProfile) -> Result<(), String> {
    let name = p.vm_name.trim();
    if !p.vm_ssh.is_empty()
        && matches!(
            p.protocol,
            Protocol::Rdp | Protocol::Rustdesk | Protocol::Vnc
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
            std::thread::sleep(Duration::from_secs(p.vm_wait.into()));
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
