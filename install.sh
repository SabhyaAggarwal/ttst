#!/bin/sh
# ttst installer — https://github.com/SabhyaAggarwal/ttst
#
#   curl -fsSL https://raw.githubusercontent.com/SabhyaAggarwal/ttst/main/install.sh | sh
#
# Options (env vars):
#   TTST_VERSION=v0.1.0     install a specific release (default: latest)
#   TTST_INSTALL_DIR=/path  where to put the binary (default: ~/.local/bin)
#
# Uninstall:
#   curl -fsSL https://raw.githubusercontent.com/SabhyaAggarwal/ttst/main/install.sh | sh -s -- --uninstall

set -eu

REPO="SabhyaAggarwal/ttst"
BIN="ttst"
INSTALL_DIR="${TTST_INSTALL_DIR:-$HOME/.local/bin}"
VERSION="${TTST_VERSION:-latest}"

if [ -t 1 ]; then
    BOLD="$(printf '\033[1m')"; DIM="$(printf '\033[2m')"; RED="$(printf '\033[31m')"
    GREEN="$(printf '\033[32m')"; YELLOW="$(printf '\033[33m')"; RESET="$(printf '\033[0m')"
else
    BOLD=""; DIM=""; RED=""; GREEN=""; YELLOW=""; RESET=""
fi

info() { printf '%s›%s %s\n' "$YELLOW" "$RESET" "$*"; }
ok()   { printf '%s✓%s %s\n' "$GREEN" "$RESET" "$*"; }
die()  { printf '%serror:%s %s\n' "$RED" "$RESET" "$*" >&2; exit 1; }

if [ "${1:-}" = "--uninstall" ]; then
    if [ -f "$INSTALL_DIR/$BIN" ]; then
        rm -f "$INSTALL_DIR/$BIN"
        ok "removed $INSTALL_DIR/$BIN"
    else
        info "$BIN is not installed in $INSTALL_DIR"
    fi
    printf '%syour history is kept in ~/.local/share/ttst — delete it if you like%s\n' "$DIM" "$RESET"
    exit 0
fi

# ---- detect platform -------------------------------------------------------
os="$(uname -s)"
arch="$(uname -m)"
case "$os" in
    Linux)   os_part="unknown-linux-musl" ;;
    Darwin)  os_part="apple-darwin" ;;
    MINGW*|MSYS*|CYGWIN*)
        die "on Windows, run this in PowerShell instead:
    irm https://raw.githubusercontent.com/$REPO/main/install.ps1 | iex" ;;
    *) die "unsupported OS: $os" ;;
esac
case "$arch" in
    x86_64|amd64)   arch_part="x86_64" ;;
    arm64|aarch64)  arch_part="aarch64" ;;
    *) die "unsupported architecture: $arch" ;;
esac
# Rosetta: prefer the native arm64 build on Apple Silicon
if [ "$os" = "Darwin" ] && [ "$arch_part" = "x86_64" ] && \
   [ "$(sysctl -n sysctl.proc_translated 2>/dev/null || echo 0)" = "1" ]; then
    arch_part="aarch64"
fi
target="$arch_part-$os_part"

# ---- downloader ------------------------------------------------------------
if command -v curl >/dev/null 2>&1; then
    fetch() { curl -fsSL --proto '=https' --tlsv1.2 -o "$2" "$1"; }
elif command -v wget >/dev/null 2>&1; then
    fetch() { wget -q -O "$2" "$1"; }
else
    die "need curl or wget"
fi

if [ "$VERSION" = "latest" ]; then
    base="https://github.com/$REPO/releases/latest/download"
else
    base="https://github.com/$REPO/releases/download/$VERSION"
fi
asset="$BIN-$target.tar.gz"

tmp="$(mktemp -d 2>/dev/null || mktemp -d -t ttst)"
trap 'rm -rf "$tmp"' EXIT INT TERM

printf '\n  %sttst%s %s— terminal typing test%s\n\n' "$BOLD" "$RESET" "$DIM" "$RESET"
info "platform: $target"
info "downloading $asset ($VERSION)"

if ! fetch "$base/$asset" "$tmp/$asset"; then
    if command -v cargo >/dev/null 2>&1; then
        info "no prebuilt binary found — building from source with cargo"
        cargo install --git "https://github.com/$REPO" --root "$tmp/cargo" --quiet
        mkdir -p "$INSTALL_DIR"
        mv "$tmp/cargo/bin/$BIN" "$INSTALL_DIR/$BIN"
    else
        die "could not download $base/$asset
  check https://github.com/$REPO/releases for available builds"
    fi
else
    # ---- verify checksum (when a tool is available) --------------------------
    if fetch "$base/$asset.sha256" "$tmp/$asset.sha256" 2>/dev/null; then
        expected="$(cut -d' ' -f1 < "$tmp/$asset.sha256")"
        if command -v sha256sum >/dev/null 2>&1; then
            actual="$(sha256sum "$tmp/$asset" | cut -d' ' -f1)"
        elif command -v shasum >/dev/null 2>&1; then
            actual="$(shasum -a 256 "$tmp/$asset" | cut -d' ' -f1)"
        else
            actual=""
        fi
        if [ -n "$actual" ]; then
            [ "$actual" = "$expected" ] || die "checksum mismatch for $asset"
            ok "checksum verified"
        fi
    fi

    tar -xzf "$tmp/$asset" -C "$tmp"
    mkdir -p "$INSTALL_DIR"
    # install via a temp name + mv so a running copy isn't clobbered mid-write
    cp "$tmp/$BIN" "$INSTALL_DIR/.$BIN.new"
    chmod 755 "$INSTALL_DIR/.$BIN.new"
    mv -f "$INSTALL_DIR/.$BIN.new" "$INSTALL_DIR/$BIN"
fi

ok "installed $("$INSTALL_DIR/$BIN" --version) to $INSTALL_DIR/$BIN"

# ---- PATH hint -------------------------------------------------------------
case ":$PATH:" in
    *":$INSTALL_DIR:"*) ;;
    *)
        shell_name="$(basename "${SHELL:-sh}")"
        case "$shell_name" in
            zsh)  rc="$HOME/.zshrc";   line="export PATH=\"$INSTALL_DIR:\$PATH\"" ;;
            bash) rc="$HOME/.bashrc";  line="export PATH=\"$INSTALL_DIR:\$PATH\"" ;;
            fish) rc="$HOME/.config/fish/config.fish"; line="fish_add_path $INSTALL_DIR" ;;
            *)    rc="your shell profile"; line="export PATH=\"$INSTALL_DIR:\$PATH\"" ;;
        esac
        printf '\n%s!%s %s is not on your PATH. Add this to %s:\n\n    %s\n' \
            "$YELLOW" "$RESET" "$INSTALL_DIR" "$rc" "$line"
        ;;
esac

printf '\n  run %sttst%s to start  ·  %sttst --help%s for options\n\n' "$BOLD" "$RESET" "$BOLD" "$RESET"
