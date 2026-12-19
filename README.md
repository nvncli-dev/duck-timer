<div align="center">
  <img src="docs/images/duck.png" alt="" width="84">
  <h1>Duck Timer</h1>
  <p>An offline speedcubing timer for Windows and Linux, built in Rust.</p>
  <p><a href="https://github.com/nvncli-dev/duck-timer/releases/latest"><strong>Download Duck Timer</strong></a> · <a href="docs/guide.md">User guide</a> · <a href="CONTRIBUTING.md">Build from source</a></p>
</div>

![Duck Timer in dark mode with a 3×3 scramble, puzzle diagram and session averages](docs/images/timer.png)

## Start a session

Download the archive for your platform from [Releases](https://github.com/nvncli-dev/duck-timer/releases/latest) and extract it.

| Platform | Archive | Launch |
| --- | --- | --- |
| Windows x64 | [Windows ZIP](https://github.com/nvncli-dev/duck-timer/releases/latest/download/Duck-Timer-Windows-x64.zip) | Open **Duck Timer.exe** inside the extracted folder. |
| Linux x64 | [Linux tarball](https://github.com/nvncli-dev/duck-timer/releases/latest/download/Duck-Timer-Linux-x64.tar.gz) | Run `./"Duck Timer"` from the extracted folder. |

Choose a puzzle and follow the scramble. Click the diagram to enlarge it.

1. Hold **Space** or press the timer until the digits turn green.
2. Release to start. Press a key or tap the timer to stop.
3. Apply **+2** or **DNF** if needed. Press **Esc** during a solve to cancel it.

With inspection enabled, tap and release once to begin the countdown, then hold and release to start the solve.

## Practice your way

| Choose an event | Set up your timer |
| --- | --- |
| ![Event picker with all 17 WCA events and FTO](docs/images/events.png) | ![Settings showing the violet theme, timer precision and display modes](docs/images/settings.png) |
| Practice all 17 WCA events plus FTO. Pick the number of cubes for Multi-Blind. | Pick a color, switch between light and dark mode, and show full time, whole seconds or three dots during solves. |

Duck Timer runs the [csTimer scramble module](https://github.com/cs0x7f/cstimer/tree/master/npm_export) locally. The first scramble for some puzzles can take a few seconds. The app prepares the next one while you practice. Fewest Moves and Multi-Blind track elapsed practice time.

## Follow your progress

![Light mode statistics showing the last 24 solves, averages and personal bests](docs/images/stats.png)

Each event has its own sessions and remembers your last selection. Switch from 3×3 to FTO and back to pick up where you left off. Review the graph, compare current and best averages, or open a history entry to correct a time or penalty. **History** and **Stats** both support CSV import and export. Preview the destination session and solve count for each event before importing.

Your sessions and settings live on your computer. The [user guide](docs/guide.md) covers backups, data locations, supported CSV columns, and how averages work.

## Development and credits

See [Contributing](CONTRIBUTING.md) for build instructions, checks, packaging and scramble generation. Duck Timer uses [egui](https://github.com/emilk/egui), QuickJS, Google's Noto Emoji duck and Material shapes. The source includes third-party notices under `assets/`. Release archives include the source and dependency notices.

Licensed under [GPL-3.0-only](LICENSE).
