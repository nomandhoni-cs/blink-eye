#!/usr/bin/env python3
"""End-to-end check of the native break screen in the real app binary.

Drives `Blink-Eye --reminder` exactly as the scheduler does: one JSON config line
on stdin, events on stdout. It opens real windows. No app data is touched.

    cargo build --manifest-path src-tauri/Cargo.toml
    python3 scripts/e2e-native-reminder.py                # small windows
    python3 scripts/e2e-native-reminder.py --fullscreen   # also covers the screen briefly
"""

import json
import os
import queue
import subprocess
import sys
import tempfile
import threading
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
NAME = "Blink-Eye.exe" if sys.platform == "win32" else "Blink-Eye"
BINARY = Path(os.environ.get("BLINK_EYE_BIN", ROOT / "src-tauri/target/debug" / NAME))
SCENES = [
    "default", "aurora", "freesprit", "beamoflife", "particles", "starry", "meteor",
    "gradient", "canvas", "iridescence", "balatro", "acidsquares", "antigravity",
    "ballpit", "crtwarp", "darkveil", "dither", "dotgrid", "faultyterminal",
    "ferrofluid", "floatinglines", "galaxy",
]
WINDOW_PROBE = """
import CoreGraphics
let pid = Int(CommandLine.arguments[1])!
for w in CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as! [[String: Any]]
where w[kCGWindowOwnerPID as String] as! Int == pid {
    let b = w[kCGWindowBounds as String] as! [String: Any]
    print(w[kCGWindowLayer as String]!, b["X"]!, b["Y"]!, b["Width"]!, b["Height"]!)
}
"""


class Child:
    def __init__(self, config, windowed=True, raw=None):
        args = [str(BINARY), "--reminder"]
        if windowed:
            args += ["--windowed", "640x400"]
        self.errors = tempfile.TemporaryFile("w+")
        self.process = subprocess.Popen(
            args, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=self.errors, text=True
        )
        self.lines = queue.Queue()
        threading.Thread(target=self._read, daemon=True).start()
        self.process.stdin.write((raw if raw is not None else json.dumps(config)) + "\n")
        self.process.stdin.flush()

    def _read(self):
        for line in self.process.stdout:
            self.lines.put(line)

    def event(self, timeout=15):
        try:
            return json.loads(self.lines.get(timeout=timeout))["event"]
        except queue.Empty:
            return None

    def exit_code(self, timeout=15):
        try:
            return self.process.wait(timeout)
        except subprocess.TimeoutExpired:
            return None

    def close(self):
        if self.process.poll() is None:
            self.process.kill()
            self.process.wait()

    def stderr(self):
        self.errors.seek(0)
        return self.errors.read()


def config(**overrides):
    base = {
        "backgroundStyle": "default", "reminderText": "E2E check", "isPremium": True,
        "isStrictMode": False, "canSnooze": True, "timerStyle": "circle", "durationSecs": 1,
        "screenTimeHours": 1, "screenTimeMinutes": 2, "isUpdateAvailable": False,
        "language": "en", "theme": "dark", "tasks": [], "soundPath": None, "allDisplays": False,
    }
    return {**base, **overrides}


def full_break(**overrides):
    """Ready, finished, clean exit, nothing alarming on stderr."""
    child = Child(config(**overrides))
    try:
        seen = [child.event(), child.event()]
        code = child.exit_code()
        errors = child.stderr()
        bad = [w for w in ("panicked", "scene failed", "GPU unavailable", "readback failed")
               if w in errors]
        if seen != ["ready", "finished"] or code != 0 or bad:
            return f"events={seen} exit={code} {bad} {errors[-300:]}"
    finally:
        child.close()


def host_disappears():
    child = Child(config(durationSecs=60))
    try:
        if child.event() != "ready":
            return "never ready"
        child.process.stdin.close()
        if child.exit_code(5) is None:
            return "overlay outlived its host"
    finally:
        child.close()


def bad_config():
    child = Child(None, raw="{not json")
    try:
        code = child.exit_code()
        if code in (0, None) or child.event(1) is not None:
            return f"exit={code}; expected a failure with no events"
    finally:
        child.close()


def x11_windows(pid):
    """(x, y, width, height) of every visible window of `pid`."""
    ids = subprocess.run(["xdotool", "search", "--onlyvisible", "--pid", str(pid)],
                         capture_output=True, text=True).stdout.split()
    found = []
    for window in ids:
        info = subprocess.run(["xwininfo", "-id", window], capture_output=True, text=True).stdout
        fields = dict(line.strip().split(":", 1) for line in info.splitlines() if ":" in line)
        found.append(tuple(int(fields[key]) for key in (
            "Absolute upper-left X", "Absolute upper-left Y", "Width", "Height")))
    return found


def x11_covers_the_screen():
    screen = subprocess.run(["xdotool", "getdisplaygeometry"],
                            capture_output=True, text=True).stdout.split()
    width, height = int(screen[0]), int(screen[1])
    child = Child(config(durationSecs=8), windowed=False)
    try:
        if child.event() != "ready":
            return "never ready"
        time.sleep(1)
        windows = x11_windows(child.process.pid)
        print(f"    screen {width}x{height}, windows (x, y, width, height):", windows)
        if not any(x <= 0 and y <= 0 and x + w >= width and y + h >= height
                   for x, y, w, h in windows):
            return "no window covers the whole screen"
    finally:
        child.close()


def covers_the_screen():
    child = Child(config(durationSecs=8), windowed=False)
    try:
        if child.event() != "ready":
            return "never ready"
        time.sleep(1)
        with tempfile.NamedTemporaryFile("w", suffix=".swift") as probe:
            probe.write(WINDOW_PROBE)
            probe.flush()
            out = subprocess.run(["swift", probe.name, str(child.process.pid)],
                                 capture_output=True, text=True, timeout=60).stdout.split("\n")
        windows = [line.split() for line in out if line]
        print("    windows (level x y width height):", windows)
        if not any(w[0] == "1000" and float(w[2]) == 0 for w in windows):
            return "no window at screen-saver level with its top at y=0"
    finally:
        child.close()


def main():
    if not BINARY.exists():
        sys.exit(f"{BINARY} not found; build the app first")
    cases = [(f"scene {s}", lambda s=s: full_break(backgroundStyle=s)) for s in SCENES]
    cases += [(f"timer {t}", lambda t=t: full_break(timerStyle=t)) for t in ("bar", "dial", "vertical")]
    cases += [
        ("light theme, Bengali, tasks", lambda: full_break(
            theme="light", language="bn", tasks=[{"id": 1, "title": "নমুনা", "reminder_time": "09:00"}])),
        ("strict mode, long text", lambda: full_break(isStrictMode=True, reminderText="long " * 100)),
        ("unknown style stays usable", lambda: full_break(backgroundStyle="nope")),
        ("exits when the host goes away", host_disappears),
        ("bad config fails without events", bad_config),
    ]
    if "--fullscreen" in sys.argv:
        if sys.platform == "darwin":
            cases.append(("covers the menu bar", covers_the_screen))
        elif os.environ.get("DISPLAY") and not os.environ.get("WAYLAND_DISPLAY"):
            cases.append(("covers the screen", x11_covers_the_screen))
        else:
            print("no automatic coverage check here; look at the screen")

    failures = 0
    for name, case in cases:
        problem = case()
        failures += bool(problem)
        print(f"{'FAIL' if problem else 'pass'}  {name}" + (f": {problem}" if problem else ""))
    print(f"\n{len(cases) - failures}/{len(cases)} passed")
    sys.exit(1 if failures else 0)


if __name__ == "__main__":
    main()
