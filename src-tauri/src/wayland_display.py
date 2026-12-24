"""Run in the target user's session over SSH. No files are installed."""
import json
import os
import pathlib
import re
import shutil
import subprocess
import sys
import time


def run(*args):
    return subprocess.check_output(args, text=True, timeout=5, stderr=subprocess.DEVNULL)


def session():
    runtime = pathlib.Path("/run/user") / str(os.getuid())
    os.environ.update(XDG_RUNTIME_DIR=str(runtime), LC_ALL="C",
                      DBUS_SESSION_BUS_ADDRESS="unix:path=" + str(runtime / "bus"))
    sockets = [p for p in runtime.glob("wayland-*") if p.is_socket()]
    if len(sockets) != 1:
        raise ValueError("ambiguous session")
    os.environ["WAYLAND_DISPLAY"] = sockets[0].name
    try:
        for line in run("systemctl", "--user", "show-environment").splitlines():
            key, _, value = line.partition("=")
            if key in ("XDG_CURRENT_DESKTOP", "SWAYSOCK", "HYPRLAND_INSTANCE_SIGNATURE"):
                os.environ[key] = value
    except (OSError, subprocess.SubprocessError):
        pass


# Each backend returns active outputs with a stable name, current mode,
# available (width, height, mode token) tuples, and a setter.
def randr():
    text = re.sub(r"\x1b\[[0-9;]*m", "", run("cosmic-randr", "list"))
    for name, body in re.findall(r"(?m)^(\S+) \(enabled\)([\s\S]*?)(?=^\S+ \((?:en|dis)abled\)|\Z)", text):
        modes = []
        active = None
        for w, h, hz, flags in re.findall(r"(\d+)x(\d+)\s+@\s+([\d.]+) Hz(.*)", body):
            token = (w, h, "--refresh", hz)
            modes.append((int(w), int(h), token))
            if "(current)" in flags:
                active = token
        yield name, active, modes, lambda m, n=name: run("cosmic-randr", "mode", n, *m)


def plasma():
    for o in json.loads(run("kscreen-doctor", "-j"))["outputs"]:
        if o["enabled"] and o["connected"]:
            modes = [(m["size"]["width"], m["size"]["height"], str(m["id"])) for m in o["modes"]]
            yield o["name"], str(o["currentModeId"]), modes, lambda m, i=o["id"]: run(
                "kscreen-doctor", f"output.{int(i)}.mode.{m}")


def wlroots(sway=False):
    data = run("swaymsg", "-t", "get_outputs", "-r") if sway else run("wlr-randr", "--json")
    for o in json.loads(data):
        if not o["active" if sway else "enabled"]:
            continue
        def token(m):
            hz = float(m["refresh"])
            if hz > 1000:
                hz /= 1000
            return f'{m["width"]}x{m["height"]}@{hz:g}Hz'
        modes = [(m["width"], m["height"], token(m)) for m in o["modes"]]
        active = o["current_mode"] if sway else next(m for m in o["modes"] if m["current"])
        name = o["name"]
        if sway:
            if not re.fullmatch(r"[a-zA-Z0-9_.-]+", name):
                raise ValueError()
            setter = lambda m, n=name: run("swaymsg", "output", n, "mode", m)
        else:
            setter = lambda m, n=name: run("wlr-randr", "--output", n, "--mode", m)
        yield name, token(active), modes, setter


def gnome():
    from gi.repository import Gio
    api = "org.gnome.Mutter.DisplayConfig"
    proxy = Gio.DBusProxy.new_for_bus_sync(Gio.BusType.SESSION, Gio.DBusProxyFlags.NONE,
                                           None, api, "/org/gnome/Mutter/DisplayConfig", api, None)
    serial, monitors, logical, props = proxy.GetCurrentState()
    # Mutter requires the entire layout. Never move or disable another screen.
    if len(logical) != 1 or len(logical[0][5]) != 1:
        raise ValueError("multi-monitor")
    x, y, scale, transform, primary, specs, _ = logical[0]
    spec, available, attrs = next(o for o in monitors if o[0] == specs[0])
    name = spec[0]
    active = next(m[0] for m in available if m[-1].get("is-current"))
    modes = [(m[1], m[2], m[0]) for m in available if scale in m[5]]
    def apply(mode):
        layout = [(x, y, scale, transform, primary, [(name, mode, {})])]
        proxy.ApplyMonitorsConfig("(uua(iiduba(ssa{sv}))a{sv})", serial, 1, layout, {})
    yield name, active, modes, apply


def detect():
    desktop = os.environ.get("XDG_CURRENT_DESKTOP", "").lower()
    if "gnome" in desktop:
        return gnome
    if "kde" in desktop or "plasma" in desktop:
        return plasma
    if os.environ.get("SWAYSOCK") and shutil.which("swaymsg"):
        return lambda: wlroots(True)
    if "cosmic" in desktop and shutil.which("cosmic-randr"):
        return randr
    if shutil.which("wlr-randr"):
        return wlroots
    if shutil.which("cosmic-randr"):
        return randr
    raise ValueError("unsupported")


def select_output(backend, requested):
    outputs = list(backend())
    if requested:
        outputs = [o for o in outputs if o[0] == requested]
    if len(outputs) != 1:
        raise ValueError("select one output")
    name, current, modes, apply = outputs[0]
    if not any(t == current for _, _, t in modes):
        raise ValueError("unknown current mode")
    return name, current, modes, apply


def watch(backend, requested, lines):
    name, initial, _, _ = select_output(backend, requested)
    last = initial
    try:
        for line in lines:
            w, h = map(int, line.split())
            _, current, modes, apply = select_output(backend, name)
            if current != last:
                return  # Respect manual changes.
            choices = [m for m in modes if m[0] >= 640 and m[1] >= 480]
            _, _, best = min(choices, key=lambda m: ((w-m[0])**2 + (h-m[1])**2, m[2] != current))
            if best != current:
                last = best
                apply(best)
                time.sleep(.45)
                if select_output(backend, name)[1] != best:
                    raise ValueError("mode rejected")
    finally:
        if last != initial:
            _, current, modes, apply = select_output(backend, name)
            if current == last and any(t == initial for _, _, t in modes):
                apply(initial)


if __name__ == "__main__":
    session()
    watch(detect(), sys.argv[1], sys.stdin)
