# Duck Timer user guide

## Practice

- Select an event with the puzzle button. Click the diagram for a larger view of the scramble. Multi-Blind cube count is at the bottom of the event picker.
- Hold Space or press the center of the timer. Release when the digits turn green. Press any key or tap to stop. Escape cancels. Use Settings for hold duration, focus mode, diagram visibility and milliseconds.
- In Settings, choose a color swatch or open **Custom** to pick your own color. The first swatch restores Duck yellow. The sun and moon button switches between light and dark versions of your palette.
- In Settings, choose **Time during solves** to show full time, whole seconds, or three dots. The timer records milliseconds in every mode. **Show milliseconds** controls the precision of results and the full timer.
- With inspection on, tap and release first, then hold and release to start the solve. The penalty is +2 at 15 seconds and DNF at 17 seconds. Blindfolded events and Fewest Moves skip inspection.
- Add a time manually or open a history entry to edit the raw time or penalty. Times, scrambles, settings and named sessions stay in this user profile on this computer. Use History or Stats to export the selected session and event to CSV.
- Open the session name to create or switch sessions. Use the pencil to rename a session or the trash icon to review deletion. Each event remembers its own selection. Renaming or deleting a session affects only that event. Deleting its last session creates an empty one.
- Choose **Import CSV** in History or Stats, select a file and review the destination for each event. Each row goes to the last selected session for its event. Duck Timer exports preserve dates, events, raw times, penalties and scrambles. Matching dated solves already in the session are skipped. The importer also accepts comma- or semicolon-separated files with a **Time** column, for example `12.34`, `14.34+` (including the penalty) or `DNF(12.34)`. Missing events use the current puzzle. Undated rows use the import time and cannot be reliably deduplicated.
- Averages remove the fastest and slowest 5% each, rounded up. DNF ranks last. The mean includes finished solves only. Stats are calculated from stored milliseconds. All events track elapsed practice times. Fewest Moves and Multi-Blind do not calculate competition scores.

## Storage and upgrades

Close the previous version before switching. Version 1.1 copies your 1.0 data from `native-v2.json` on first launch, keeping that file as a backup. A shared session becomes an independent session in each event where it has solves. Empty sessions stay with the event selected at upgrade. Events with no sessions start with Session 1. If neither native profile exists, Duck Timer reads a temporary copy of the previous Duck Timer profile if available. The original Electron storage is left untouched. Later changes are independent. If the original is on another machine, its history does not transfer with the app.

Native data is stored in `native-v3.json` inside the Duck Timer directory under the user's configuration directory (normally `~/.config/Duck Timer` on Linux and `%APPDATA%\Duck Timer` on Windows). CSV exports go to Downloads and use a numbered suffix when needed. To use a separate profile for testing, set `DUCK_TIMER_HOME`.

For a full backup, close Duck Timer and copy `native-v3.json` to a safe place. To restore it, close the app, save a copy of the current file, then replace it with your backup. CSV export covers only the selected session and event.
