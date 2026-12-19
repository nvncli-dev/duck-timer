<div align="center">
  <img src="docs/images/duck.png" alt="" width="84">
  <h1>Duck Timer</h1>
  <p>A speedcubing timer for Windows and Linux. It works offline and saves your solves on your computer.</p>
  <p><a href="https://github.com/nvncli-dev/duck-timer/releases/latest"><strong>Download Duck Timer</strong></a> · <a href="docs/guide.md">User guide</a> · <a href="CONTRIBUTING.md">Build from source</a></p>
</div>

![Duck Timer in dark mode with a 3×3 scramble, puzzle diagram and session averages](docs/images/timer.png)

## Download and open Duck Timer

- **Windows x64** — Download the [Windows ZIP](https://github.com/nvncli-dev/duck-timer/releases/latest/download/Duck-Timer-Windows-x64.zip), extract it, then double-click **Duck Timer.exe**.
- **Linux x64** — Download the [Linux archive](https://github.com/nvncli-dev/duck-timer/releases/latest/download/Duck-Timer-Linux-x64.tar.gz) and extract it. Open a terminal in the folder that contains **Duck Timer** and run `./"Duck Timer"`.

You can also find both downloads on the [Releases page](https://github.com/nvncli-dev/duck-timer/releases/latest).

## Time your first solve

Click the puzzle button to pick an event. Follow the scramble at the top of the timer. Click the diagram for a closer look.

1. Hold **Space** or press and hold the timer until the digits turn green.
2. Let go to start solving.
3. Press any key or tap the timer to stop. You can add **+2** or mark the solve **DNF** (did not finish) afterwards.

To cancel a solve, press **Esc** while the timer is running. If you turn on inspection, tap and release first to start the countdown. Then start your solve as usual.

## Choose a puzzle and set up the timer

| Events | Settings |
| --- | --- |
| ![Event picker with all 17 WCA events and FTO](docs/images/events.png) | ![Settings showing the violet theme, timer precision and display modes](docs/images/settings.png) |

Duck Timer covers all 17 WCA events plus Face-Turning Octahedron (FTO). For Multi-Blind, you can choose how many cubes to scramble. For both Multi-Blind and Fewest Moves, the timer records how long you practice without calculating a competition score.

The [csTimer scramble module](https://github.com/cs0x7f/cstimer/tree/master/npm_export) runs on your computer. The first scramble for some puzzles can take a few seconds. Duck Timer gets the next one ready while you solve.

In **Settings**, pick a color and choose what you see during a solve. You can show the full time, just the seconds, or three dots. The sun and moon button switches between light and dark mode.

## Check your progress

![Stats in light mode with a graph of the last 24 solves, averages and personal bests](docs/images/stats.png)

Each event remembers its own sessions. If you switch from 3×3 to FTO and back, you'll return to the same 3×3 session.

Open **Stats** to see your recent solves on a graph and compare your current averages with your best. To fix a time or penalty, open the solve in **History**.

You can import and export CSV files from either screen. Before you import, you'll see how many solves will go into each event's selected session.

The [user guide](docs/guide.md) explains how averages work, which CSV columns you can use, where your data lives and how to back it up.

## Code and credits

Duck Timer is written in Rust and uses [egui](https://github.com/emilk/egui), QuickJS, Google's Noto Emoji duck and Google's Material shapes. The [contributor guide](CONTRIBUTING.md) explains how to build, test and package the app, and how it generates scrambles.

You'll find third-party notices in `assets/` in the repository. Both desktop downloads include the source code and notices for the libraries Duck Timer uses.

Licensed under [GPL-3.0-only](LICENSE).
