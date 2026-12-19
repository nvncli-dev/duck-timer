# Duck Timer user guide

## Start and stop the timer

Click the puzzle button to choose an event. For Multi-Blind, set the number of cubes at the bottom of the list. Click the scramble diagram if you want a larger view.

1. Hold **Space** or press and hold the middle of the timer.
2. When the digits turn green, let go to start.
3. Press any key or tap the timer to stop. If you want to cancel the attempt instead, press **Esc** while you're solving.

You can also enter a time by hand. To fix a solve you've saved, open it in **History**. You can change the time before penalties or edit the penalty itself.

### Use inspection

With inspection on, tap and release **Space** or the timer once to start the countdown. When you're ready to solve, hold until the digits turn green and let go.

If you start at 15 seconds, Duck Timer adds two seconds (**+2**). At 17 seconds, it marks the solve **DNF** (did not finish). Blindfolded events and Fewest Moves skip inspection.

## Change what you see during a solve

Open **Settings** and find **Time during solves**.

| Option | What you'll see |
| --- | --- |
| **Full time** | The running time, including fractions of a second |
| **Seconds only** | Whole seconds |
| **Hidden (…)** | Three dots until you stop the timer |

Duck Timer always saves times to the millisecond. **Show milliseconds** switches between two and three decimal places for results and the full timer.

In **Settings**, you can also change how long you need to hold to start, turn on focus mode during solves, or hide the scramble diagram.

### Pick a color

Click a color in **Settings** or choose **Custom** to pick your own. The first color brings back **Duck yellow**. Use the sun and moon button to switch between light and dark mode with the same color.

## Manage sessions

Click the session name to create a session or switch to another one. Each event remembers the last session you used. For example, you can have a session called “Practice” in both 3×3 and FTO and keep the solves separate.

Click the pencil to rename a session. Click the trash icon to review what you're about to delete before you confirm. Both actions affect only the current event. If you delete its last session, Duck Timer creates an empty one.

## Read your stats

Duck Timer calculates stats from the saved milliseconds, even if you hide the decimals while solving.

- **Session mean** uses only finished solves.
- **Mean of 3** counts all three solves. If one is a DNF, the result is DNF.
- **Averages of 5 or more** drop the fastest 5% and the slowest 5%, rounding up on each end. For an average of 5, that leaves the middle three times. A DNF counts as slower than any finished solve. If a DNF remains after dropping the slowest results, the average is DNF.

All events measure elapsed practice time. For Fewest Moves and Multi-Blind, you get a time without a competition score.

## Move solves between timers

### Export a session

Choose the event and session you want to save. Open **History** or **Stats** and click **Export CSV**. The file goes to Downloads. If a file with that name already exists, Duck Timer adds a number to the new filename.

The CSV includes dates, events, times before penalties, penalties and scrambles. It covers only the selected session in that event. To save all sessions and settings together, [back up your profile](#back-up-or-restore-your-profile).

### Import a CSV file

1. Choose the session you want to import into. If the file contains several events, select a session in each event first. Duck Timer remembers those choices.
2. Open **History** or **Stats**, click **Import CSV** and choose the file.
3. Check the session name and solve count for each event in the preview, then confirm.

If a row has no event, it goes to the puzzle you have open. Duck Timer skips matching dated solves already in the destination session. If a row has no date, Duck Timer uses the import time. Importing that file twice can give you duplicates.

### CSV files from other apps

Use commas or semicolons to separate columns. A single column named `Time` is enough.

| Value in `Time` | How Duck Timer reads it |
| --- | --- |
| `12.34` | A 12.34-second solve |
| `14.34+` | A 12.34-second solve with a +2 penalty already included in the total |
| `DNF(12.34)` | A 12.34-second attempt marked DNF |

Duck Timer also understands `Date`, `Event`, `Penalty` and `Scramble`. If you include `Raw seconds`, Duck Timer uses it instead of `Time`. Put the time before penalties in `Raw seconds` and any penalty in `Penalty`.

## Back up or restore your profile

Duck Timer keeps your times, scrambles, named sessions and settings in a file called `native-v3.json` on your computer. Here's where you'll usually find it.

| System | Profile file |
| --- | --- |
| Windows | `%APPDATA%\Duck Timer\native-v3.json` |
| Linux | `~/.config/Duck Timer/native-v3.json` |

**To back up everything**, close Duck Timer and copy the file somewhere safe. If you're moving to another computer, take the file with you. Copying the app alone won't move your history.

**To restore a backup**, close Duck Timer. Keep a copy of the current file in case you want to go back, then replace it with your backup.

If you want a separate profile for testing, set `DUCK_TIMER_HOME` to a different folder before starting Duck Timer.

## Upgrade from an older version

Close the old version before opening the new one. On the first launch, if you have an older `native-v2.json` profile, Duck Timer copies your data into the new format and keeps the old file as a backup.

- If you used one session for several events, each event gets its own session with just its solves.
- Empty sessions stay with the event you had selected when you upgraded.
- Events with no sessions start with **Session 1**.

If neither native profile exists, Duck Timer looks for a profile from the old Electron app. If it finds one, it reads a temporary copy and leaves the original alone. After that, changes in one version won't affect the other.
