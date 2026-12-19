# Working on Duck Timer

## Build and run the app

Install stable Rust with support for the 2024 edition and a C compiler.

- **Linux** — You'll also need a linker, `pkg-config` and the development libraries for your desktop and graphics system.
- **Windows** — Use the MSVC Rust toolchain. Install the Visual Studio C++ Build Tools and the Windows SDK.

Open a terminal in the project folder. The first command builds Duck Timer. The second runs it.

```sh
cargo build --release --locked
cargo run --release --locked
```

If you want to try changes without touching your solves, set `DUCK_TIMER_HOME` to an empty folder before you run the app. On Linux, this command creates a temporary folder for you.

```sh
DUCK_TIMER_HOME="$(mktemp -d)" cargo run --release --locked
```

## Check your changes

```sh
cargo fmt --check
cargo test --release --locked
```

The tests check scramble generation for all 18 events. Use release mode so the solvers run at full speed.

If you changed the timer, try starting and stopping with both **Space** and the mouse. Check that you can cancel a solve and start one with inspection on. If you changed how profiles work, try opening a copy of an older profile.

### Test the desktop app on Linux

The smoke test clicks through the app in a separate virtual display. Install Python 3, Xvfb, xauth, xdotool and ImageMagick. Build the app first, then run this command.

```sh
DUCK_ISOLATED_DISPLAY=1 xvfb-run -a -s '-screen 0 1450x1000x24' python3 scripts/smoke.py target/release/duck-timer
```

To test the Windows build with Wine, replace `target/release/duck-timer` with the path to the `.exe` file. Put the path in quotes if it contains spaces.

## Package the Windows and Linux builds

Start with a fresh checkout on Linux x64. Install Python 3 and MinGW-w64. Make sure the MinGW-w64 tools, including `windres`, are on your `PATH`.

```sh
rustup target add x86_64-pc-windows-gnu
python3 scripts/package.py
(cd release && sha256sum -c SHA256SUMS)
```

The script puts the Windows ZIP, Linux tarball, source archive and checksums in `release/`. The last command checks the three archives against those checksums.

For the next build, choose a new folder so you can keep the previous files.

```sh
DUCK_OUTPUT=target/packages python3 scripts/package.py
(cd target/packages && sha256sum -c SHA256SUMS)
```

Keep generated packages and local profiles out of Git.

## How Duck Timer generates scrambles

Duck Timer includes version 0.1.5 of the [csTimer module](https://github.com/cs0x7f/cstimer/tree/master/npm_export). A Rust background thread runs it in QuickJS. It uses csTimer's generators for the WCA events and picks a random state for FTO. The diagram comes from the same moves you see on screen.

These scrambles are for practice. The [WCA requires TNoodle](https://www.worldcubeassociation.org/regulations/scrambles) for official competitions.

The first scramble for FTO, 4×4 or Multi-Blind can take several seconds. While you solve, Duck Timer prepares the next scramble.

### Rebuild the 4×4 tables

The 4×4 solver uses precomputed move and pruning tables. If you need to rebuild them, run this command.

```sh
node scripts/tables.cjs
```

The script also checks six scrambles against the original generator. It uses fixed seeds so both generators start with the same inputs. This optional step is the only one that needs Node.js.
