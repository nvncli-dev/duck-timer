# Working on Duck Timer

Use stable Rust with the 2024 edition and a C compiler. Linux builds need a linker, pkg-config, and the development libraries for the desktop and graphics stack. On Windows, use the MSVC Rust toolchain with the Visual Studio C++ build tools and Windows SDK.

## Build and run

```sh
cargo build --release --locked
cargo run --release --locked
```

Set `DUCK_TIMER_HOME` to an empty directory to work with disposable data. On Linux, for example, run `DUCK_TIMER_HOME="$(mktemp -d)" cargo run --release --locked`.

## Check a change

```sh
cargo fmt --check
cargo test --release --locked
```

The generator checks include all 18 events. Use release mode for the scramble solvers. For a Linux desktop smoke test, install Python 3, Xvfb, xauth, xdotool and ImageMagick, then run in an isolated display.

```sh
DUCK_ISOLATED_DISPLAY=1 xvfb-run -a -s '-screen 0 1450x1000x24' python3 scripts/smoke.py target/release/duck-timer
```

Pass a Windows executable to the same script to run it with Wine. For changes to the timer, also check both Space and pointer input, cancellation, and inspection. For profile changes, try opening a copy of an earlier profile.

## Package both platforms

From Linux x64 with Python 3 and MinGW-w64 (including windres) on PATH, run the following in a fresh checkout.

```sh
rustup target add x86_64-pc-windows-gnu
python3 scripts/package.py
(cd release && sha256sum -c SHA256SUMS)
```

The script creates a Windows ZIP, Linux tarball, source archive and checksums. Set `DUCK_OUTPUT` to a new directory for each subsequent build. Keep generated packages and local profiles out of Git.

## Scramble engine

The bundled [csTimer module](https://github.com/cs0x7f/cstimer/tree/master/npm_export) 0.1.5 runs in an embedded QuickJS context on a background Rust thread, using the WCA event generators and random-state FTO. It draws a diagram from the exact sequence shown. These are practice scrambles. The [WCA requires TNoodle](https://www.worldcubeassociation.org/regulations/scrambles) for official competitions.

A second scramble is generated in advance. The first FTO, 4×4 or Multi-Blind request can take several seconds. The 4×4 solver reads precomputed move and pruning tables. Regenerate those files and check six fixed-seed scrambles against the original with `node scripts/tables.cjs`. Node is only needed for that optional maintenance step.
