#!/usr/bin/env python3
"""Full-app check: scheduler -> native break -> database (macOS or Linux X11, ~4 minutes).

Launches the debug app with HOME pointing at a temporary directory, so real
settings and statistics are never touched. Takes over the screen for a few
seconds, three times. Needs the screen on and the Vite server running.

    bun run dev                                          # in another terminal
    cargo build --manifest-path src-tauri/Cargo.toml
    python3 scripts/e2e-native-scheduler.py

A build made with `--features tauri/custom-protocol` needs no Vite server.
"""

import json
import os
import signal
import sqlite3
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BINARY = Path(os.environ.get("BLINK_EYE_BIN", ROOT / "src-tauri/target/debug/Blink-Eye"))
DURATION = 6
PROBE = """
import CoreGraphics
let pid = Int(CommandLine.arguments[1])!
for w in CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as! [[String: Any]]
where w[kCGWindowOwnerPID as String] as! Int == pid && w[kCGWindowLayer as String] as! Int == 1000 {
    print("overlay")
}
"""


def children(pid):
    out = subprocess.run(["pgrep", "-P", str(pid), "-f", "--", "--reminder"],
                         capture_output=True, text=True).stdout
    return [int(line) for line in out.split()]


def alive(pid):
    state = subprocess.run(["ps", "-o", "stat=", "-p", str(pid)],
                           capture_output=True, text=True).stdout.strip()
    return bool(state) and not state.startswith("Z")


def wait_for(what, condition, timeout):
    end = time.time() + timeout
    while time.time() < end:
        value = condition()
        if value:
            return value
        time.sleep(0.5)
    raise AssertionError(f"timed out waiting for {what}")


def data_dir(home, identifier):
    if sys.platform == "darwin":
        return home / "Library/Application Support" / identifier
    return home / ".local/share" / identifier


def check(name, passed, detail=""):
    print(f"{'pass' if passed else 'FAIL'}  {name}" + (f"  ({detail})" if detail else ""))
    if not passed:
        raise AssertionError(name)


def main():
    identifier = json.loads((ROOT / "src-tauri/tauri.conf.json").read_text())["identifier"]
    home = Path(tempfile.mkdtemp(prefix="blink-eye-e2e-"))
    data = data_dir(home, identifier)
    data.mkdir(parents=True)
    database = data / "appconfig.db"
    with sqlite3.connect(database) as db:
        db.execute("CREATE TABLE config (key TEXT PRIMARY KEY, value TEXT)")
        db.executemany("INSERT INTO config VALUES (?, ?)", {
            "blinkEyeReminderInterval": "1",
            "blinkEyeReminderDuration": str(DURATION),
            "reminderRenderer": "native",
            "isUserOnboarded": "true",
        }.items())

    def stat(key):
        with sqlite3.connect(database) as db:
            row = db.execute("SELECT value FROM config WHERE key = ?", (key,)).fetchone()
        return int(row[0]) if row else 0

    probe = home / "probe.swift"
    probe.write_text(PROBE)

    environment = {**os.environ, "HOME": str(home)}
    for key in ("XDG_DATA_HOME", "XDG_CONFIG_HOME", "XDG_CACHE_HOME"):
        environment.pop(key, None)

    def overlay_windows(pid):
        if sys.platform != "darwin":
            found = subprocess.run(
                ["xdotool", "search", "--onlyvisible", "--name", "Take A Break Reminder"],
                capture_output=True, text=True)
            return bool(found.stdout.split())
        return "overlay" in subprocess.run(
            ["swift", str(probe), str(pid)], capture_output=True, text=True,
            env={**os.environ}, timeout=60).stdout

    log = (home / "app.log").open("w")
    app = subprocess.Popen([str(BINARY), "--minimized"], stdout=log, stderr=log,
                           env=environment)
    child = None
    print(f"app pid {app.pid}, data in {home}")
    try:
        # 1. A break that runs to the end.
        child = wait_for("the first native break", lambda: children(app.pid), 100)[0]
        time.sleep(3)
        check("native child stays up mid-break", alive(child))
        check("no webview overlay alongside it", not overlay_windows(app.pid))
        wait_for("the child to exit", lambda: not alive(child), DURATION + 15)
        time.sleep(2)
        check("completed break recorded once", stat("totalBreaksCompleted") == 1,
              f"totalBreaksCompleted={stat('totalBreaksCompleted')}")
        check("not counted as a snooze", stat("totalSnoozes") == 0)

        # 2. The renderer is killed mid-break.
        child = wait_for("the second break", lambda: children(app.pid), 100)[0]
        time.sleep(3)
        os.kill(child, signal.SIGKILL)
        wait_for("the webview fallback", lambda: overlay_windows(app.pid), 20)
        check("webview takes over after a crash", True)
        wait_for("the fallback to finish", lambda: stat("totalBreaksCompleted") == 2, DURATION + 30)
        check("fallback break recorded once", stat("totalBreaksCompleted") == 2)

        # 3. The app quits mid-break.
        child = wait_for("the third break", lambda: children(app.pid), 100)[0]
        time.sleep(3)
        app.kill()
        app.wait()
        wait_for("the orphaned child to exit", lambda: not alive(child), 10)
        check("no overlay left after the app dies", True)
        check("interrupted break not recorded", stat("totalBreaksCompleted") == 2)
        print("\nall passed")
    except AssertionError as error:
        log.flush()
        print(f"\nFAILED: {error}\n--- app log ---\n{(home / 'app.log').read_text()[-3000:]}")
        sys.exit(1)
    finally:
        if app.poll() is None:
            app.kill()
        if child and alive(child):
            os.kill(child, signal.SIGKILL)


if __name__ == "__main__":
    main()
