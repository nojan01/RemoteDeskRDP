use super::*;

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum Action {
    Check,
    Test,
    Persist,
}

fn enabled(p: &RemoteProfile) -> bool {
    p.protocol == Protocol::Rdp
        && !p.is_krdp()
        && p.rdp_target != cups::Target::Windows
        && p.audio
        && !p.audio_ssh.is_empty()
}

fn run(p: &RemoteProfile, action: Action) -> Result<(), String> {
    if !enabled(p) {
        return Err("audio.target".into());
    }
    let ssh = read_profiles()?
        .into_iter()
        .find(|g| {
            g.protocol == Protocol::Ssh
                && g.id == p.audio_ssh
                && g.id != p.vm_ssh
                && g.host.trim().eq_ignore_ascii_case(p.host.trim())
                && !g.username.trim().is_empty()
                && g.username.trim() == p.username.trim()
        })
        .ok_or("audio.target")?;
    validate_profile(&ssh)?;
    let arg = match action {
        Action::Check => "check",
        Action::Test => "test",
        Action::Persist => "persist",
    };
    let script = format!("sh -s -- {arg}");
    let mut child = vbox::transport(&ssh, &script)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| "audio.ssh")?;
    let written = child
        .stdin
        .take()
        .unwrap()
        .write_all(include_bytes!("linux_audio.sh"));
    let status = child.wait().map_err(|_| "audio.ssh")?;
    match status.code() {
        Some(0) if written.is_ok() => Ok(()),
        Some(41) => Err("audio.tools".into()),
        Some(42) => Err("audio.pipe".into()),
        Some(43) => Err("audio.config".into()),
        Some(44) => Err("audio.sink".into()),
        Some(45) => Err("audio.sound".into()),
        _ => Err("audio.ssh".into()),
    }
}

#[tauri::command]
pub(super) async fn linux_audio_step(profile: RemoteProfile, action: Action) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || run(&profile, action))
        .await
        .map_err(|_| "audio.ssh")?
}

pub(super) fn launch(app: &tauri::AppHandle, p: &RemoteProfile) {
    if !enabled(p) {
        return;
    }
    let profile = p.clone();
    let app = app.clone();
    std::thread::spawn(move || {
        if let Err(message) = run(&profile, Action::Check) {
            let _ = app.emit_to(
                "main",
                "linux-audio-failed",
                SessionFailed {
                    id: profile.id,
                    message,
                },
            );
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_explicit_rdp_audio_uses_ssh() {
        let mut p = crate::tests::profile();
        p.audio = true;
        assert!(!enabled(&p));
        p.audio_ssh = "linux".into();
        assert!(enabled(&p));
        p.rdp_target = cups::Target::Krdp;
        assert!(!enabled(&p));
        p.rdp_target = cups::Target::Gnome;
        assert!(enabled(&p));
        p.audio = false;
        assert!(!enabled(&p));
        p.audio = true;
        p.protocol = Protocol::Vrde;
        assert!(!enabled(&p));
    }

    #[test]
    #[ignore = "Requires explicit RDP and SSH test profiles and plays a short sound"]
    fn live_linux_audio() {
        let profiles = read_profiles().unwrap();
        let name = std::env::var("REMOTEDESK_AUDIO_RDP").unwrap();
        let guest = std::env::var("REMOTEDESK_AUDIO_SSH").unwrap();
        let mut p = profiles
            .iter()
            .find(|p| p.protocol == Protocol::Rdp && p.name == name)
            .unwrap()
            .clone();
        p.audio_ssh = profiles
            .iter()
            .find(|p| p.protocol == Protocol::Ssh && p.name == guest)
            .unwrap()
            .id
            .clone();
        run(&p, Action::Check).unwrap();
        run(&p, Action::Test).unwrap();
        p.host = "different.invalid".into();
        assert_eq!(run(&p, Action::Check).unwrap_err(), "audio.target");
    }
}
