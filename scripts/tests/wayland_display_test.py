"""Run with python3 -B scripts/tests/wayland_display_test.py."""
import json
from pathlib import Path
import sys
import unittest
from unittest.mock import Mock, patch

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "src-tauri/src"))
import wayland_display as wd


class DisplayTest(unittest.TestCase):
    def test_restore_and_manual_override(self):
        for manual in (False, True):
            history = ["small"]
            modes = [(1280, 800, "small"), (1600, 900, "large")]

            def read():
                yield "DP-1", history[-1], modes, history.append

            def events():
                yield "1580 906"
                yield "1600 900"
                if manual:
                    history.append("small")

            with patch.object(wd.time, "sleep"):
                wd.watch(read, "", events())
            self.assertEqual(history, ["small", "large", "small"])

    def test_ambiguous(self):
        read = lambda: [(n, 1, [(800, 600, 1)], None) for n in ("A", "B")]
        with self.assertRaises(ValueError):
            wd.select_output(read, "")
        self.assertEqual(wd.select_output(read, "B")[0], "B")

    @patch.object(wd, "run")
    def test_plasma(self, run):
        run.return_value = json.dumps({"outputs": [dict(name="DP-1", connected=True,
            enabled=True, id=4, currentModeId="7", modes=[dict(id="7", size=dict(width=800, height=600))])]})
        wd.select_output(wd.plasma, "")[3]("7")
        run.assert_called_with("kscreen-doctor", "output.4.mode.7")

    @patch.object(wd, "run")
    def test_wlr_and_sway(self, run):
        for sway in (False, True):
            mode = dict(width=1600, height=900, refresh=60000 if sway else 60, current=True)
            run.return_value = json.dumps([dict(name="DP-1", active=True, enabled=True,
                                                current_mode=mode, modes=[mode])])
            _, current, _, apply = wd.select_output(lambda: wd.wlroots(sway), "")
            apply(current)
            self.assertEqual(run.call_args.args[-1], "1600x900@60Hz")

    def test_mutter(self):
        repo = Mock()
        proxy = repo.Gio.DBusProxy.new_for_bus_sync.return_value
        spec = ("DP-1", "vendor", "model", "serial")
        mode = ("id", 1280, 800, 60., 1., [1.], {"is-current": True})
        proxy.GetCurrentState.return_value = (42, [(spec, [mode], {})],
                                             [(0, 0, 1., 0, True, [spec], {})], {})
        with patch.dict(sys.modules, {"gi": Mock(), "gi.repository": repo}):
            wd.select_output(wd.gnome, "")[3]("id")
            self.assertEqual(proxy.ApplyMonitorsConfig.call_args.args[1:3], (42, 1))


if __name__ == "__main__":
    unittest.main()
