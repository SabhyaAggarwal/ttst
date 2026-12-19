# ttst

A fast, minimal typing speed test for your terminal. One small binary, no runtime, works on macOS, Linux and Windows.

```
                         ttst · time 30

          24   87 wpm   96%
          some lead room house why between continue act after
          four story learn best war here sense travel system
          because turn people place little world very still

                    tab restart  ·  esc quit
```

## Install

**macOS / Linux**

```sh
curl -fsSL https://raw.githubusercontent.com/SabhyaAggarwal/ttst/main/install.sh | sh
```

**Windows** (PowerShell)

```powershell
irm https://raw.githubusercontent.com/SabhyaAggarwal/ttst/main/install.ps1 | iex
```

The installer detects your OS and CPU (x86_64 / ARM64), downloads the matching prebuilt binary from the latest GitHub release, verifies its SHA-256 checksum, and puts it in `~/.local/bin` (Windows: `%LOCALAPPDATA%\Programs\ttst`, added to your PATH).

Options: `TTST_VERSION=v0.1.0` to pin a version, `TTST_INSTALL_DIR=/somewhere` to change the location. Re-run the same command to update.

**From source** (needs Rust): `cargo install --git https://github.com/SabhyaAggarwal/ttst`

**Uninstall:** `curl -fsSL https://raw.githubusercontent.com/SabhyaAggarwal/ttst/main/install.sh | sh -s -- --uninstall` (Windows: delete `%LOCALAPPDATA%\Programs\ttst`).

## Usage

```sh
ttst              # 30 second test
ttst -t 60        # 60 second test
ttst -w 50        # type 50 words
ttst -pn          # add punctuation and numbers
ttst --stats      # personal bests and averages
```

| key | action |
| --- | --- |
| `tab` | restart with new words |
| `esc` | quit |
| `ctrl+w`, `ctrl/alt+backspace` | delete word |
| `r` (results screen) | repeat the same words |

The timer starts on your first keystroke. Mistyped words can be revisited with backspace; correct ones are locked in.

## Results

- **wpm**: correctly typed characters (correct words plus their spaces) ÷ 5, per minute
- **raw**: every character typed ÷ 5, per minute, mistakes included
- **acc**: correct keystrokes ÷ all keystrokes
- **consistency**: how steady your per-second speed was (100% minus its coefficient of variation)
- **chars**: correct / incorrect / extra / missed

Each result is appended to `history.csv` in `~/.local/share/ttst` (`$XDG_DATA_HOME/ttst` if set; Windows `%APPDATA%\ttst`; override with `TTST_HOME`). Personal bests are tracked per mode.

## Releasing

Push a tag like `v0.1.0`. GitHub Actions builds binaries for 6 targets (Linux musl x86_64/aarch64, macOS x86_64/arm64, Windows x86_64/arm64), attaches them with checksums to a GitHub release, and the install scripts pick them up automatically.

## License

MIT
