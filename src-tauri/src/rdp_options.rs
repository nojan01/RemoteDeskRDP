//! Strictly typed, one argument per line. Never pass arbitrary profile text
//! through to FreeRDP (file, channel and credential options in particular).
use super::*;
use std::collections::HashSet;

fn decimal(value: &str, max: u32) -> Option<u32> {
    if !value.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    value.parse().ok().filter(|n| *n <= max)
}

fn keyboard(layout: &str, remap: &str) -> Result<Option<String>, String> {
    let mut parts = Vec::new();
    if !layout.trim().is_empty() {
        parts.push(format!("layout:{}", layout.trim()));
    }
    let raw = remap.trim();
    if !raw.is_empty() {
        if remap.len() > 4096 || remap.chars().any(char::is_control) {
            return Err("err.remap".into());
        }
        let mut sources = HashSet::new();
        for entry in raw.strip_prefix("/kbd:").unwrap_or(raw).split(',') {
            let pair = entry.trim().strip_prefix("remap:").unwrap_or(entry.trim());
            let (src, dst) = pair.split_once('=').ok_or("err.remap")?;
            let code = |s: &str| decimal(s.trim(), 511).filter(|n| *n > 0).ok_or("err.remap");
            let (src, dst) = (code(src)?, code(dst)?);
            if !sources.insert(src) {
                return Err("err.remapDuplicate".into());
            }
            parts.push(format!("remap:{src}={dst}"));
        }
    }
    Ok((!parts.is_empty()).then(|| format!("/kbd:{}", parts.join(","))))
}

fn option(line: &str) -> Option<(&str, String)> {
    if let Some(key) = line.strip_prefix(['+', '-']) {
        return matches!(
            key,
            "fonts"
                | "wallpaper"
                | "themes"
                | "aero"
                | "window-drag"
                | "menu-anims"
                | "compression"
                | "heartbeat"
                | "mouse-motion"
                | "grab-keyboard"
                | "decorations"
        )
        .then(|| (key, line.to_owned()));
    }
    let (key, value) = line.strip_prefix('/')?.split_once(':')?;
    let max = match key {
        "compression-level" => 3,
        "frame-ack" => u32::MAX,
        "timeout" => 600000,
        _ => return None,
    };
    Some((key, format!("/{key}:{}", decimal(value, max)?)))
}

pub(super) fn arguments(p: &RemoteProfile) -> Result<Vec<String>, String> {
    let mut args = Vec::new();
    if let Some(kbd) = keyboard(&p.keyboard_layout, &p.keyboard_remap)? {
        args.push(kbd);
    }
    if p.extra_rdp_args.len() > 4096 {
        return Err("err.optionsLength".into());
    }
    let mut keys = HashSet::new();
    for (index, line) in p.extra_rdp_args.lines().enumerate() {
        let line = line.trim_matches(' ');
        if line.is_empty() {
            continue;
        }
        let (key, arg) = option(line).ok_or_else(|| err1("err.optionLine", index + 1))?;
        if !keys.insert(key) {
            return Err(err1("err.optionDuplicate", index + 1));
        }
        args.push(arg);
    }
    if keys.contains("compression-level") && args.iter().any(|a| a == "-compression") {
        return Err("err.optionCompression".into());
    }
    Ok(args)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::profile;
    #[test]
    fn issue_one_and_combined_layout() {
        let mut p = profile();
        for input in [
            "41=86, 86=41",
            "remap:41=86,remap:86=41",
            "/kbd:remap:41=86,remap:86=41",
        ] {
            p.keyboard_remap = input.into();
            assert_eq!(arguments(&p).unwrap(), ["/kbd:remap:41=86,remap:86=41"]);
        }
        p.keyboard_layout = "0x00000407".into();
        p.extra_rdp_args = "+fonts\r\n\n-wallpaper\n/timeout:15000".into();
        let saved: RemoteProfile =
            serde_json::from_value(serde_json::to_value(&p).unwrap()).unwrap();
        let args = rdp_arguments(&saved, Backend::Sdl).unwrap();
        assert_eq!(args.iter().filter(|a| a.starts_with("/kbd:")).count(), 1);
        assert!(args.windows(4).any(|a| a
            == [
                "/kbd:layout:0x00000407,remap:41=86,remap:86=41",
                "+fonts",
                "-wallpaper",
                "/timeout:15000"
            ]));
    }

    #[test]
    fn old_profiles_keep_their_arguments() {
        let p = profile();
        let mut json = serde_json::to_value(&p).unwrap();
        let object = json.as_object_mut().unwrap();
        for key in ["keyboardRemap", "extraRdpArgs"] {
            assert!(object.remove(key).is_some());
        }
        let old = serde_json::from_value(json).unwrap();
        assert_eq!(
            rdp_arguments(&p, Backend::Sdl).unwrap(),
            rdp_arguments(&old, Backend::Sdl).unwrap()
        );
    }

    #[test]
    fn reject_invalid_or_duplicate_sources() {
        for value in [
            "1=2,01=3",
            "0=2",
            "1=512",
            "1=2,",
            "2=-3",
            "1=2\n/p:test",
            "1=2=3",
            "/kbd:layout:123",
        ] {
            assert!(keyboard("", value).is_err());
        }
    }

    #[test]
    fn reject_conflicts_and_untrusted_arguments() {
        let mut p = profile();
        for input in [
            "/p:test",
            "/v:other",
            "/cert:ignore",
            "/args-from:stdin",
            "/drive:foo,/tmp",
            "/kbd:layout:1",
            "/dvc:foo",
            "+fonts -wallpaper",
            "-themes\n+themes",
            "/timeout:600001",
            "/frame-ack:-1",
            "/compression-level:4",
            "-compression\n/compression-level:1",
            "+fonts\0",
            "/timeout:1\r/p:test",
        ] {
            p.extra_rdp_args = input.into();
            assert!(validate_profile(&p).is_err(), "{input}");
        }
    }
}
