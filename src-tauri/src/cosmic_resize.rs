use super::*;
use core_foundation::{
    base::{CFType, TCFType},
    dictionary::CFDictionary,
    number::CFNumber,
    string::CFString,
};
use core_graphics::{display::CGDisplay, window};
use std::sync::mpsc::{self, RecvTimeoutError};

type Size = (u32, u32);

fn field(d: &CFDictionary, key: &str) -> Option<CFType> {
    let key = CFString::new(key);
    let ptr = *d.find(key.as_CFTypeRef())?;
    // The dictionary retains its values for the duration of this lookup.
    Some(unsafe { CFType::wrap_under_get_rule(ptr) })
}
fn number(d: &CFDictionary, key: &str) -> Option<u32> {
    field(d, key)?
        .downcast::<CFNumber>()?
        .to_f64()
        .map(|n| n.round() as u32)
}

// Window metadata only. Ignore the connection dialog, overlays and minimized windows.
pub(super) fn viewport(pid: u32) -> Option<Size> {
    let list = window::copy_window_info(window::kCGWindowListOptionOnScreenOnly, 0)?;
    let (w, h) = list
        .iter()
        .filter_map(|ptr| {
            // CGWindowListCopyWindowInfo returns an array of CFDictionary objects.
            let d: CFDictionary = unsafe { TCFType::wrap_under_get_rule((*ptr).cast()) };
            if number(&d, "kCGWindowOwnerPID")? != pid || number(&d, "kCGWindowLayer")? != 0 {
                return None;
            }
            let b = field(&d, "kCGWindowBounds")?.downcast::<CFDictionary>()?;
            Some((number(&b, "Width")?, number(&b, "Height")?))
        })
        .filter(|&(w, h)| w >= 640 && h >= 480)
        .max_by_key(|&(w, h)| u64::from(w) * u64::from(h))?;
    let full = CGDisplay::active_displays().ok()?.into_iter().any(|id| {
        let size = CGDisplay::new(id).bounds().size;
        (size.width as u32, size.height as u32) == (w, h)
    });
    // Quartz bounds include the SDL title bar in windowed mode.
    Some((w, if full { h } else { h - 32 }))
}

const SETUP: &str = r#"
export XDG_RUNTIME_DIR=/run/user/$(id -u)
set -- "$XDG_RUNTIME_DIR"/wayland-*
unset WAYLAND_DISPLAY
for f do
    [ -S "$f" ] || continue
    [ -z "$WAYLAND_DISPLAY" ] || exit 1
    export WAYLAND_DISPLAY="${f##*/}"
done
[ -n "$WAYLAND_DISPLAY" ] || exit 1
"#;

fn nearest(list: &str, (w, h): Size) -> Option<(Size, Size)> {
    let mut modes = Vec::new();
    let mut current = None;
    let mut output = false;
    for line in list.lines() {
        if line.contains("(enabled)") {
            if output || line.split_whitespace().next() != Some("Virtual-1") {
                return None;
            }
            output = true;
        }
        let mut words = line.split_whitespace();
        let Some((x, y)) = words.next().and_then(|v| v.split_once('x')) else {
            continue;
        };
        if words.next() != Some("@") {
            continue;
        }
        let size = (x.parse::<u32>().ok()?, y.parse::<u32>().ok()?);
        if line.contains("(current)") {
            current = Some(size)
        }
        if size.0 >= 640 && size.1 >= 480 {
            modes.push(size)
        }
    }
    if !output {
        return None;
    }
    let best = modes.into_iter().min_by_key(|&(x, y)| {
        let dx = i64::from(x) - i64::from(w);
        let dy = i64::from(y) - i64::from(h);
        dx.saturating_mul(dx).saturating_add(dy.saturating_mul(dy))
    })?;
    Some((current?, best))
}

fn adjust(g: &RemoteProfile, size: Size, stop: &mpsc::Receiver<()>) -> Option<()> {
    let query = format!("{SETUP} timeout 5 cosmic-randr list | sed -E 's/\\x1B\\[[0-9;]*m//g'");
    let (old, new) = nearest(&vbox::run(g, &query).ok()?, size)?;
    if old != new {
        if !matches!(stop.try_recv(), Err(mpsc::TryRecvError::Empty)) {
            return None;
        }
        vbox::run(
            g,
            &format!(
                "{SETUP} timeout 5 cosmic-randr mode Virtual-1 {} {}",
                new.0, new.1
            ),
        )
        .ok()?;
    }
    Some(())
}

pub(super) fn launch(p: &RemoteProfile, pid: u32) -> Option<mpsc::Sender<()>> {
    if p.protocol != Protocol::Vrde
        || p.resize_behavior != ResizeBehavior::Scale
        || p.multimon
        || p.resize_guest.is_empty()
        || p.resize_guest == p.vm_ssh
    {
        return None;
    }
    let guest = read_profiles()
        .ok()?
        .into_iter()
        .find(|g| g.id == p.resize_guest && g.protocol == Protocol::Ssh)?;
    validate_profile(&guest).ok()?;
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut last = None;
        let mut wait_ticks = 2;
        let mut applied = None;
        while let Err(RecvTimeoutError::Timeout) = rx.recv_timeout(Duration::from_millis(400)) {
            let size = viewport(pid);
            if size != last {
                last = size;
                wait_ticks = 2;
                continue;
            }
            if size == applied {
                continue;
            }
            let Some(size) = size else { continue };
            wait_ticks -= 1;
            if wait_ticks > 0 {
                continue;
            }
            if adjust(&guest, size, &rx).is_some() {
                applied = Some(size)
            } else {
                // Allow the boot and login screens to pass without repeated SSH attempts.
                wait_ticks = 25;
            }
        }
    });
    Some(tx)
}

#[cfg(test)]
mod tests {
    use super::*;
    const MODES: &str =
        "Virtual-1 (enabled)\n 1600x900 @ 60 Hz\n 1280x800 @ 60 Hz (current) (preferred)\n";
    #[test]
    fn closest_supported_size() {
        assert_eq!(
            nearest(MODES, (1510, 890)),
            Some(((1280, 800), (1600, 900)))
        );
        assert_eq!(
            nearest(MODES, (1280, 800)),
            Some(((1280, 800), (1280, 800)))
        );
    }
    #[test]
    fn refuse_ambiguous_outputs() {
        assert!(nearest(&format!("{MODES}Virtual-2 (enabled)"), (1280, 800)).is_none());
        assert!(nearest(&MODES.replace("Virtual-1", "HDMI-A-1"), (1280, 800)).is_none());
        assert!(nearest("", (1280, 800)).is_none());
    }
    #[test]
    #[ignore = "requires explicit guest profile and a visible test window at 1600x900 or 1280x800"]
    fn live_cosmic() {
        let Ok(name) = std::env::var("REMOTEDESK_COSMIC_GUEST") else {
            return;
        };
        let pid = std::env::var("REMOTEDESK_COSMIC_PID")
            .unwrap()
            .parse()
            .unwrap();
        let size = viewport(pid).expect("no visible console");
        println!("viewport {size:?}");
        let guest = read_profiles()
            .unwrap()
            .into_iter()
            .find(|g| g.name == name && g.protocol == Protocol::Ssh)
            .unwrap();
        let (_tx, rx) = mpsc::channel();
        let query = format!("{SETUP} timeout 5 cosmic-randr list | sed -E 's/\\x1B\\[[0-9;]*m//g'");
        let current = || nearest(&vbox::run(&guest, &query).ok()?, size).map(|p| p.0);
        let original = current().unwrap();
        let target = nearest(&vbox::run(&guest, &query).unwrap(), size)
            .unwrap()
            .1;
        assert_ne!(original, target);
        let mut profile = guest.clone();
        profile.protocol = Protocol::Vrde;
        profile.resize_behavior = ResizeBehavior::Scale;
        profile.resize_guest = guest.id.clone();
        let guard = launch(&profile, pid).unwrap();
        std::thread::sleep(Duration::from_secs(3));
        std::thread::sleep(Duration::from_secs(2));
        let result = current();
        let shrink = std::env::var_os("REMOTEDESK_TEST_SHRINK").is_some();
        let after = if shrink {
            std::thread::sleep(Duration::from_secs(5));
            current()
        } else {
            None
        };
        drop(guard);
        println!("original {original:?}, expected {target:?}, observed {result:?}");
        adjust(&guest, original, &rx).unwrap();
        std::thread::sleep(Duration::from_secs(2));
        assert_eq!(current(), Some(original));
        assert_eq!(result, Some(target));
        if shrink {
            assert_eq!(after, Some(original));
        }
    }
}
