//! Reverse SSHFS: the guest's passive sshfs and the Mac's restricted SFTP
//! server speak directly over one SSH session, with no listening socket.
use super::*;
use std::process::Child;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::thread;

pub(super) fn enabled(p: &RemoteProfile) -> bool {
    !p.share_guest.is_empty()
        && match p.protocol {
            Protocol::Vrde | Protocol::Rustdesk => true,
            Protocol::Rdp | Protocol::Vnc => p.folder_mode == FolderMode::Sshfs,
            _ => false,
        }
}

pub(super) fn validate(p: &RemoteProfile) -> Result<(), String> {
    if !enabled(p) {
        return Ok(());
    }
    let mut names = std::collections::HashSet::new();
    if p.share_guest == p.vm_ssh || p.share_guest == p.id {
        return Err("err.shareTarget".into());
    }
    for f in &p.ssh_folders {
        let n = f.name.trim();
        if n.is_empty()
            || n == "."
            || n == ".."
            || n.contains('/')
            || n.chars().any(char::is_control)
            || !names.insert(n)
            || !Path::new(&f.path).is_absolute()
            || f.path.chars().any(char::is_control)
        {
            return Err("err.shareFolder".into());
        }
    }
    Ok(())
}

fn server(path: &Path, write: bool) -> std::io::Result<Command> {
    let root = path.canonicalize()?;
    if !root.is_dir() || root.parent().is_none() || dirs::home_dir().as_ref() == Some(&root) {
        return Err(std::io::ErrorKind::InvalidInput.into());
    }
    let mut cmd = Command::new("/usr/bin/sandbox-exec");
    let mut policy = String::from(
        r#"(version 1)(deny default)(import "system.sb")
(allow process-exec (literal "/usr/libexec/sftp-server"))
(allow file-read* (literal "/usr/libexec/sftp-server") (subpath (param "ROOT")))"#,
    );
    if write {
        policy.push_str(r#"(allow file-write* (subpath (param "ROOT")))"#);
    }
    // realpath needs metadata on ancestors, never directory listings.
    for (i, p) in root.ancestors().enumerate() {
        let key = if i == 0 {
            "ROOT".into()
        } else {
            format!("P{i}")
        };
        cmd.arg("-D").arg(format!(
            "{key}={}",
            p.to_str().ok_or(std::io::ErrorKind::InvalidInput)?
        ));
        policy.push_str(&format!(
            r#"(allow file-read-metadata (literal (param "{key}")))"#
        ));
    }
    cmd.args(["-p", &policy, "/usr/libexec/sftp-server", "-d"])
        .arg(root)
        .args([
            "-P",
            "symlink,hardlink,readlink,expand-path,home-directory,users-groups-by-id",
            "-u",
            "077",
        ]);
    if !write {
        cmd.arg("-R");
    }
    Ok(cmd)
}

fn mount(name: &str, write: bool) -> String {
    format!(
        r#"set -eu
umask 077
command -v sshfs >/dev/null || exit 42
base="$HOME/RemoteDeskRDP"
mkdir -p "$base"
test ! -L "$base"
dir="$base"/{}
if ! mkdir "$dir" 2>/dev/null; then
  test ! -L "$dir" && test -d "$dir" && test "$(stat -c %u "$dir")" = "$(id -u)" || exit 43
  mountpoint -q "$dir" && exit 43
  entries=$(find "$dir" -mindepth 1 -maxdepth 1 -print -quit) || exit 43
  test -z "$entries" || exit 43
fi
exec 9< "$dir"
flock -n 9 || exit 43
mountpoint -q "$dir" && exit 43
cleanup() {{
  rmdir "$dir" 2>/dev/null || :
}}
trap cleanup EXIT
trap 'exit 1' HUP TERM INT
sshfs :./ "$dir" -f -o passive,auto_unmount,nodev,nosuid,noexec,{}"#,
        quote_posix_shell(name.trim()),
        if write { "rw" } else { "ro" }
    )
}

struct Process(Child);
impl Drop for Process {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[cfg(unix)]
fn pair(g: &RemoteProfile, f: &SharedFolder, write: bool) -> std::io::Result<(Process, Process)> {
    let mut local = Process(
        server(Path::new(&f.path), write)?
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?,
    );
    let remote = Process(
        vbox::transport(g, &mount(&f.name, write))
            .stdin(local.0.stdout.take().unwrap())
            .stdout(local.0.stdin.take().unwrap())
            .stderr(Stdio::null())
            .spawn()?,
    );
    Ok((local, remote))
}

pub(super) fn cancelled(rx: &Receiver<()>, ms: u64) -> bool {
    !matches!(
        rx.recv_timeout(Duration::from_millis(ms)),
        Err(std::sync::mpsc::RecvTimeoutError::Timeout)
    )
}

#[cfg(unix)]
fn serve(p: &RemoteProfile, rx: &Receiver<()>) -> Result<(), String> {
    let g = read_profiles()?
        .into_iter()
        .find(|g| g.id == p.share_guest && g.protocol == Protocol::Ssh)
        .ok_or("err.shareTarget")?;
    validate_profile(&g)?;
    let deadline = std::time::Instant::now() + Duration::from_secs(900);
    while !vbox::ready(&g) {
        if cancelled(rx, 1500) {
            return Ok(());
        }
        if std::time::Instant::now() >= deadline {
            return Err("err.shareTarget".into());
        }
    }
    let mut pairs = Vec::new();
    for f in &p.ssh_folders {
        if cancelled(rx, 0) {
            return Ok(());
        }
        pairs.push(pair(&g, f, p.share_write).map_err(|_| "err.shareFolder")?);
    }
    while !cancelled(rx, 250) {
        for (local, remote) in &mut pairs {
            if let Some(status) = remote.0.try_wait().map_err(|_| "err.shareTunnel")? {
                return Err(match status.code() {
                    Some(42) => "err.shareMissing",
                    Some(43) => "err.shareBusy",
                    _ => "err.shareTunnel",
                }
                .into());
            }
            if local.0.try_wait().map_err(|_| "err.shareTunnel")?.is_some() {
                return Err("err.shareTunnel".into());
            }
        }
    }
    Ok(())
}

type Worker = (Sender<()>, thread::JoinHandle<()>);
static WORKERS: Mutex<Vec<(String, Worker)>> = Mutex::new(Vec::new());
static EXITING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub(super) fn shutdown() {
    EXITING.store(true, Ordering::SeqCst);
    let mut workers = WORKERS.lock().unwrap_or_else(|e| e.into_inner());
    for (_, (tx, _)) in workers.iter() {
        let _ = tx.send(());
    }
    for (_, (_, task)) in workers.drain(..) {
        let _ = task.join();
    }
}
#[tauri::command]
pub(super) fn stop_rustdesk_shares(
    window: tauri::WebviewWindow,
    profile_id: String,
) -> Result<(), String> {
    if window.label() != "main" {
        return Err("err.shareTarget".into());
    }
    let mut list = WORKERS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(idx) = list
        .iter()
        .position(|(id, _)| id.starts_with(&format!("rustdesk:{profile_id}:")))
    {
        let (_, (tx, task)) = list.swap_remove(idx);
        let _ = tx.send(());
        let _ = task.join();
    }
    Ok(())
}
pub(super) struct Guard(String);
impl Drop for Guard {
    fn drop(&mut self) {
        let mut workers = WORKERS.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(idx) = workers.iter().position(|(id, _)| id == &self.0) {
            let (_, (tx, task)) = workers.swap_remove(idx);
            let _ = tx.send(());
            let _ = task.join();
        }
    }
}

pub(super) fn launch(app: &tauri::AppHandle, p: &RemoteProfile) -> Option<Guard> {
    if !enabled(p) || p.ssh_folders.is_empty() {
        return None;
    }
    worker(app, p, false)
}

pub(super) fn launch_printer(app: &tauri::AppHandle, p: &RemoteProfile) -> Option<Guard> {
    cups::enabled(p).then(|| worker(app, p, true)).flatten()
}

fn worker(app: &tauri::AppHandle, p: &RemoteProfile, printer: bool) -> Option<Guard> {
    let p = p.clone();
    let app = app.clone();
    let (tx, rx) = channel();
    let mut workers = WORKERS.lock().unwrap_or_else(|e| e.into_inner());
    if EXITING.load(Ordering::SeqCst) {
        return None;
    }
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let id = if printer {
        format!("cups:{}", SEQ.fetch_add(1, Ordering::Relaxed))
    } else if p.protocol == Protocol::Rustdesk {
        let prefix = format!("rustdesk:{}:", p.id);
        if workers.iter().any(|(k, _)| k.starts_with(&prefix)) {
            return None;
        }
        format!("{prefix}{}", SEQ.fetch_add(1, Ordering::Relaxed))
    } else {
        p.id.clone()
    };
    let task = thread::spawn(move || {
        #[cfg(unix)]
        if let Err(message) = if printer {
            cups::serve(&app, &p, &rx)
        } else {
            serve(&p, &rx)
        } {
            if !cancelled(&rx, 0) {
                let _ = app.emit_to("main", "share-failed", SessionFailed { id: p.id, message });
            }
        }
    });
    workers.push((id.clone(), (tx, task)));
    Some(Guard(id))
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;
    #[test]
    fn sandboxed_sftp() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("Mac Fotos");
        fs::create_dir(&root).unwrap();
        fs::write(root.join("inside"), "data").unwrap();
        fs::write(temp.path().join("outside"), "private").unwrap();
        std::os::unix::fs::symlink(temp.path().join("outside"), root.join("link")).unwrap();
        for write in [false, true] {
            let cmd = server(&root, write).unwrap();
            let wrapper = temp.path().join("server");
            use std::os::unix::fs::PermissionsExt;
            fs::write(
                &wrapper,
                format!(
                    "#!/bin/sh\nexec /usr/bin/sandbox-exec {}\n",
                    cmd.get_args()
                        .map(|s| quote_posix_shell(s.to_str().unwrap()))
                        .collect::<Vec<_>>()
                        .join(" ")
                ),
            )
            .unwrap();
            fs::set_permissions(&wrapper, fs::Permissions::from_mode(0o700)).unwrap();
            let mut client = Command::new("/usr/bin/sftp")
                .current_dir(temp.path())
                .args(["-b", "-", "-D"])
                .arg(wrapper)
                .stdin(Stdio::piped())
                .stderr(Stdio::piped())
                .stdout(Stdio::null())
                .spawn()
                .unwrap();
            client
                .stdin
                .take()
                .unwrap()
                .write_all(
                    b"get inside copy\n-get link leak\n-get ../outside leak2\n-put copy new\n",
                )
                .unwrap();
            let out = client.wait_with_output().unwrap();
            assert!(
                out.status.success(),
                "{}",
                String::from_utf8_lossy(&out.stderr)
            );
            assert_eq!(fs::read(temp.path().join("copy")).unwrap(), b"data");
            assert!(!temp.path().join("leak").exists());
            assert!(!temp.path().join("leak2").exists());
            assert_eq!(root.join("new").exists(), write);
        }
    }
}

#[test]
fn mount_refuses_files_and_links() {
    let tmp = tempfile::tempdir().unwrap();
    let base = tmp.path().join("RemoteDeskRDP");
    fs::create_dir(&base).unwrap();
    let dir = base.join("Downloads");
    fs::create_dir(&dir).unwrap();
    fs::write(dir.join(".hidden"), "keep").unwrap();
    let script = mount("Downloads", true)
        .replace("stat -c %u", "stat -f %u")
        .replace("command -v sshfs", "true")
        .replace("sshfs :./", "exit 77 #");
    let run = || {
        Command::new("sh")
            .env("HOME", tmp.path())
            .args(["-c", &script])
            .status()
            .unwrap()
            .code()
    };
    assert_eq!(run(), Some(43));
    assert_eq!(fs::read(dir.join(".hidden")).unwrap(), b"keep");
    fs::rename(&dir, base.join("existing")).unwrap();
    std::os::unix::fs::symlink(base.join("existing"), &dir).unwrap();
    assert_eq!(run(), Some(43));
}

#[cfg(all(test, target_os = "macos"))]
#[test]
#[ignore = "Requires an explicitly configured Linux test guest"]
fn live_reverse_mount() {
    let Ok(id) = std::env::var("REMOTEDESK_TEST_GUEST") else {
        return;
    };
    let g = read_profiles()
        .unwrap()
        .into_iter()
        .find(|p| p.name == id && p.protocol == Protocol::Ssh)
        .unwrap();
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("Mac Test");
    fs::create_dir(&root).unwrap();
    fs::write(root.join("Grüße.txt"), "Mac").unwrap();
    let name = format!(
        "Test {}",
        temp.path().file_name().unwrap().to_string_lossy()
    );
    let f = SharedFolder {
        name: name.clone(),
        path: root.to_str().unwrap().into(),
    };
    // Simulate the empty mount point left by an interrupted SSH connection.
    let setup = format!(
        "mkdir -p \"$HOME/RemoteDeskRDP\"/{}",
        quote_posix_shell(&name)
    );
    assert!(vbox::transport(&g, &setup).status().unwrap().success());
    for write in [false, true] {
        let mut tunnel = pair(&g, &f, write).unwrap();
        let script = format!(
            r#"dir="$HOME/RemoteDeskRDP"/{}
for i in $(seq 1 30); do mountpoint -q "$dir" && break; sleep .2; done
mountpoint -q "$dir" || exit 3
cd "$dir" || exit 4
test "$(cat Grüße.txt)" = Mac || exit 5
if echo Gast > Antwort; then echo rw; else echo ro; fi"#,
            quote_posix_shell(&name)
        );
        let out = vbox::transport(&g, &script).output().unwrap();
        eprintln!(
            "read/write: {:?}, status {:?}, local {:?}, remote {:?}",
            String::from_utf8_lossy(&out.stdout),
            out.status,
            tunnel.0 .0.try_wait(),
            tunnel.1 .0.try_wait()
        );
        drop(tunnel);
        let clean = format!(
            r#"dir="$HOME/RemoteDeskRDP"/{}
for i in $(seq 1 30); do test ! -e "$dir" && exit 0; sleep .2; done
mountpoint "$dir"; exit 1"#,
            quote_posix_shell(&name)
        );
        assert!(
            vbox::transport(&g, &clean).status().unwrap().success(),
            "cleanup"
        );
        assert!(out.status.success());
        assert_eq!(
            String::from_utf8_lossy(&out.stdout).trim(),
            if write { "rw" } else { "ro" }
        );
        if write {
            assert_eq!(fs::read(root.join("Antwort")).unwrap(), b"Gast\n");
        } else {
            assert!(!root.join("Antwort").exists());
        }
    }
}
