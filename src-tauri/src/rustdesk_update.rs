use semver::Version;
use std::{path::Path, process::Command};

const BUNDLED: &str = "1.5.5";
const API: &str = "https://api.github.com/repos/rustdesk/rustdesk/releases/latest";

fn installed() -> Result<Option<Version>, String> {
    let mut paths = vec![std::path::PathBuf::from("/Applications/RustDesk.app")];
    if let Some(home) = dirs::home_dir() {
        paths.push(home.join("Applications/RustDesk.app"));
    }
    for path in paths {
        if path.exists() {
            return read_version(&path).map(Some);
        }
    }
    Ok(None)
}

fn read_version(path: &Path) -> Result<Version, String> {
    let out = Command::new("/usr/bin/plutil")
        .args(["-extract", "CFBundleShortVersionString", "raw", "-o", "-"])
        .arg(path.join("Contents/Info.plist"))
        .output()
        .map_err(|e| e.to_string())?;
    Version::parse(String::from_utf8_lossy(&out.stdout).trim()).map_err(|e| e.to_string())
}

fn latest() -> Option<Version> {
    let output = Command::new("/usr/bin/curl")
        .args([
            "-q",
            "-fsS",
            "--max-time",
            "8",
            "--max-filesize",
            "2000000",
            API,
        ])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let release: serde_json::Value = serde_json::from_slice(&output.stdout).ok()?;
    let version = Version::parse(release["tag_name"].as_str()?.trim_start_matches('v')).ok()?;
    let name = format!("rustdesk-{version}-aarch64.dmg");
    release["assets"]
        .as_array()?
        .iter()
        .any(|a| a["name"] == name)
        .then_some(version)
}

#[derive(serde::Serialize)]
pub struct Status {
    installed: Option<String>,
    available: String,
    online: bool,
    offer: bool,
}

fn status(current: Option<Version>, remote: Option<Version>) -> Status {
    let minimum = Version::parse(BUNDLED).unwrap();
    let online = remote.is_some();
    let available = remote.unwrap_or_else(|| minimum.clone()).max(minimum);
    Status {
        offer: current.as_ref().is_none_or(|v| v < &available),
        installed: current.map(|v| v.to_string()),
        available: available.to_string(),
        online,
    }
}

#[tauri::command(async)]
pub fn rustdesk_status() -> Result<Status, String> {
    Ok(status(installed()?, latest()))
}

#[tauri::command(async)]
pub fn open_rustdesk_installer(version: String) -> Result<(), String> {
    let target = Version::parse(&version).map_err(|e| e.to_string())?;
    if installed()?.is_some_and(|v| v >= target) {
        return Ok(());
    }
    // Only the pinned companion package can be opened as an installer.
    // Later upstream versions use the official macOS disk image.
    let package = version == BUNDLED;
    let url = if package {
        format!("https://github.com/nojan01/RemoteDeskRDP/releases/download/v{}/RustDesk-{BUNDLED}-aarch64.pkg", env!("CARGO_PKG_VERSION"))
    } else {
        format!("https://github.com/rustdesk/rustdesk/releases/download/{target}/rustdesk-{target}-aarch64.dmg")
    };
    let dir = tempfile::Builder::new()
        .prefix("RemoteDeskRDP-")
        .tempdir()
        .map_err(|e| e.to_string())?;
    let file = dir.path().join(if package {
        "RustDesk.pkg"
    } else {
        "RustDesk.dmg"
    });
    let download = Command::new("/usr/bin/curl")
        .args([
            "-q",
            "-fsSL",
            "--proto",
            "=https",
            "--max-time",
            "180",
            "--max-filesize",
            "200000000",
            "-o",
        ])
        .arg(&file)
        .arg(url)
        .status()
        .map_err(|e| e.to_string())?;
    if !download.success() {
        return Err("download".into());
    }
    if package {
        let sig = Command::new("/usr/sbin/pkgutil")
            .arg("--check-signature")
            .arg(&file)
            .output()
            .map_err(|e| e.to_string())?;
        if !sig.status.success()
            || !String::from_utf8_lossy(&sig.stdout)
                .contains("Developer ID Installer: Norbert Jander (TXF2V79Z6N)")
            || !Command::new("/usr/sbin/spctl")
                .args(["-a", "-t", "install"])
                .arg(&file)
                .status()
                .is_ok_and(|s| s.success())
        {
            return Err("signature".into());
        }
    }
    if !Command::new("/usr/bin/open")
        .arg(&file)
        .status()
        .is_ok_and(|s| s.success())
    {
        return Err("open".into());
    }
    // Installer and DiskImageMounter read the file asynchronously.
    let _ = dir.keep();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn offer_install_or_upgrade_without_downgrading() {
        let v = |s| Some(Version::parse(s).unwrap());
        assert!(status(None, None).offer);
        assert!(status(v("1.5.4"), None).offer);
        assert!(!status(v("1.5.5"), v("1.5.5")).offer);
        assert!(status(v("1.5.9"), v("1.5.10")).offer);
        assert!(!status(v("1.6.0"), v("1.5.5")).offer);
        assert!(!status(v("1.5.5"), None).online);
    }
}
