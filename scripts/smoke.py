"""Desktop smoke test. Run in a private Xvfb display with xdotool and optional Wine."""
from pathlib import Path
import tempfile
import json
import subprocess as sp
import sys
import os
import time

binary = Path(sys.argv[1]).resolve()
windows = binary.suffix.lower() == ".exe"
command = ["wine", str(binary)] if windows else [str(binary)]
assert os.environ.get("DUCK_ISOLATED_DISPLAY") == "1", "Use a dedicated Xvfb display"

def x(*args):
    return sp.check_output(["xdotool", *map(str, args)], text=True).strip()

def click(xpos, ypos):
    x("mousemove", "--window", win, xpos, ypos, "click", 1)
    time.sleep(0.18)

def wait_window():
    for _ in range(120):
        try:
            return x("search", "--onlyvisible", "--name", "^Duck Timer$").splitlines()[0]
        except (sp.CalledProcessError, IndexError):
            time.sleep(0.15)
    raise RuntimeError("Duck Timer did not open")

def state():
    return json.loads((root / "native-v3.json").read_text())

with tempfile.TemporaryDirectory() as d:
    root = Path(d)
    profile = ("Z:" + d.replace("/", "\\")) if windows else d
    env = {**os.environ, "DUCK_TIMER_HOME":profile}
    app = sp.Popen(command, env=env)
    try:
        win = wait_window()
        x("windowfocus", win)
        time.sleep(3.5)
        assert not state()["solves"]
        x("keydown","space")
        time.sleep(.48)
        x("keyup","space")
        time.sleep(.65)
        x("key","s")
        time.sleep(.5)
        first = state()["solves"][0]
        assert 500 < first["ms"] < 1000 and first["scramble"]
        click(533,602)
        assert state()["solves"][0]["penalty"] == "+2"
        click(597,602)
        assert state()["solves"][0]["penalty"] == "DNF"
        click(597,602)
        click(1106,646)
        x("type","12.345")
        x("key","Return")
        time.sleep(.5)
        assert state()["solves"][1]["ms"] == 12345
        click(607,50)
        click(300,248)
        x("key","ctrl+a")
        x("type","1:02.03")
        x("key","Return")
        time.sleep(.4)
        assert state()["solves"][1]["ms"] == 62030
        click(732,52)
        click(945,187)
        assert first["scramble"] in (root/"Downloads"/"duck-timer-333.csv").read_text()
        click(487,50)
        click(990,648)
        assert state()["inspection"]
        x("key","space")
        time.sleep(.4)
        x("key","Escape")
        click(990,648)
        assert not state()["inspection"]
        x("mousemove","--window",win,610,434,"mousedown",1)
        time.sleep(.5)
        x("mouseup",1)
        time.sleep(.7)
        click(610,420)
        assert len(state()["solves"]) == 3
        click(696,602)
        click(720,440)
        assert len(state()["solves"]) == 2
        click(1046,53)
        assert state()["theme"] == "light"
        click(1022,187)
        x("key","Escape")
        click(170,148)
        click(625,266)
        assert state()["event"] == "222"
        time.sleep(1)
        click(1106,646)
        x("type","8.543")
        x("key","Return")
        time.sleep(.3)
        assert state()["solves"][-1]["event"] == "222"
        assert state()["solves"][-1]["ms"] == 8543
        click(1150,52)
        click(712,303)
        assert state()["type_time"]
        x("key","Escape")
        time.sleep(.3)
        count = len(state()["solves"])
        x("type","99")
        x("key","Escape")
        x("type","1235")
        x("key","BackSpace","4","Return","Return")
        time.sleep(.5)
        solves = state()["solves"]
        assert len(solves) == count + 1 and solves[-1]["ms"] == 12340
        assert solves[-1]["scramble"] and solves[-1]["event"] == "222"
        print(binary.name, "desktop exercise passed")
    except Exception:
        sp.run(["import","-window","root",str(binary.parent/"failure.png")])
        raise
    finally:
        if app.poll() is None:
            app.terminate()
            try: app.wait(timeout=4)
            except sp.TimeoutExpired: app.kill()
