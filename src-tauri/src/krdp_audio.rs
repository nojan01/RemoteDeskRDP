use super::*;
use std::os::fd::AsRawFd;
use std::process::Child;

extern "C" {
    fn play_krdp_pcm(fd: libc::c_int) -> libc::c_int;
}

pub(super) struct Stream(Arc<Mutex<Option<Child>>>);

impl Drop for Stream {
    fn drop(&mut self) {
        stop(&self.0);
    }
}

fn stop(slot: &Mutex<Option<Child>>) -> bool {
    if let Some(mut child) = slot.lock().unwrap().take() {
        let _ = child.kill();
        let _ = child.wait();
        return true;
    }
    false
}

fn matches_user(p: &RemoteProfile, ssh: &RemoteProfile) -> bool {
    ssh.protocol == Protocol::Ssh
        && ssh.id == p.krdp_audio_ssh
        && ssh.id != p.vm_ssh
        && ssh.host.trim().eq_ignore_ascii_case(p.host.trim())
        && !ssh.username.trim().is_empty()
}

fn start(p: &RemoteProfile) -> Result<(Stream, std::process::ChildStdout), String> {
    let ssh = read_profiles()?
        .into_iter()
        .find(|s| matches_user(p, s))
        .ok_or("audio.krdpError")?;
    validate_profile(&ssh)?;
    let mut child = vbox::transport(&ssh, "sh -s")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| "audio.krdpError")?;
    let mut input = child.stdin.take().unwrap();
    let output = child.stdout.take().unwrap();
    let stream = Stream(Arc::new(Mutex::new(Some(child))));
    input
        .write_all(include_bytes!("krdp_audio.sh"))
        .map_err(|_| "audio.krdpError")?;
    Ok((stream, output))
}

pub(super) fn launch(app: &tauri::AppHandle, p: &RemoteProfile) -> Option<Stream> {
    if !p.is_krdp() || p.krdp_audio_ssh.is_empty() {
        return None;
    }
    let app = app.clone();
    let id = p.id.clone();
    let report = move || {
        let _ = app.emit_to(
            "main",
            "linux-audio-failed",
            SessionFailed {
                id,
                message: "audio.krdpError".into(),
            },
        );
    };
    let Ok((stream, mut output)) = start(p) else {
        report();
        return None;
    };
    let slot = stream.0.clone();
    std::thread::spawn(move || {
        let mut header = [0; 8];
        if output.read_exact(&mut header).is_ok() && &header == b"KRDPPCM1" {
            // The owned pipe remains open throughout the synchronous call.
            unsafe {
                play_krdp_pcm(output.as_raw_fd());
            }
        }
        if stop(&slot) {
            report();
        }
    });
    Some(stream)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn separate_ssh_login_only_on_same_host() {
        let mut p = crate::tests::profile();
        let mut s = p.clone();
        s.protocol = Protocol::Ssh;
        s.username = "plasma".into();
        s.id = "ssh".into();
        assert!(!matches_user(&p, &s));
        p.krdp_audio_ssh = s.id.clone();
        assert!(matches_user(&p, &s));
        s.host = "other.invalid".into();
        assert!(!matches_user(&p, &s));
    }
    #[test]
    fn dropping_session_closes_pipe() {
        let child = Command::new("/bin/sleep").arg("60").spawn().unwrap();
        let slot = Arc::new(Mutex::new(Some(child)));
        drop(Stream(slot.clone()));
        assert!(!stop(&slot));
    }
    #[test]
    #[ignore = "Requires macOS audio output"]
    fn playback_silence() {
        let mut f = tempfile::tempfile().unwrap();
        f.write_all(&[0; 3840 * 4]).unwrap();
        std::io::Seek::rewind(&mut f).unwrap();
        assert_eq!(unsafe { play_krdp_pcm(f.as_raw_fd()) }, 0);
    }
}
