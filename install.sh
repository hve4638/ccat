#!/usr/bin/env bash
#
# ccat installer — installs the `ccat` binary in one shot.
#
# Primary path: copy the committed pre-built binary from dist/ onto your PATH.
#   → No Rust/C toolchain required. Works on glibc-based Linux x86_64.
#
# Fallback: if no matching pre-built binary exists (or it can't run on this
# machine, e.g. a different arch / musl-only distro), build from source with
# cargo instead — which then DOES require the Rust toolchain + a C compiler.
#
# Usage:  ./install.sh
#
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
INSTALL_DIR="${HOME}/.local/bin"

say()  { printf '\033[1;34m==>\033[0m %s\n' "$*"; }
warn() { printf '\033[1;33mwarn:\033[0m %s\n' "$*" >&2; }
err()  { printf '\033[1;31merror:\033[0m %s\n' "$*" >&2; }

PLATFORM="$(uname -m)-$(uname -s | tr '[:upper:]' '[:lower:]')"   # e.g. x86_64-linux
PREBUILT="${SCRIPT_DIR}/dist/ccat-${PLATFORM}"

# --- try the committed pre-built binary -----------------------------------
install_prebuilt() {
  [ -f "$PREBUILT" ] || { warn "no pre-built binary for '${PLATFORM}' in dist/"; return 1; }

  mkdir -p "$INSTALL_DIR"
  local dest="${INSTALL_DIR}/ccat"
  cp "$PREBUILT" "$dest"
  chmod +x "$dest"

  # Verify it actually runs here (catches glibc/arch mismatches).
  if ! "$dest" --help >/dev/null 2>&1; then
    warn "pre-built binary copied but does not run on this machine."
    rm -f "$dest"
    return 1
  fi

  say "Installed (pre-built): $dest"
  return 0
}

# --- fallback: build from source ------------------------------------------
install_from_source() {
  say "Falling back to building from source…"
  if ! command -v cargo >/dev/null 2>&1; then
    err "cargo (Rust toolchain) not found — cannot build from source."
    err "Install Rust:  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
    exit 1
  fi
  if ! command -v cc >/dev/null 2>&1 \
    && ! command -v gcc >/dev/null 2>&1 \
    && ! command -v clang >/dev/null 2>&1; then
    err "No C compiler (cc/gcc/clang) found — tree-sitter grammars need one to build."
    err "Install build tools, e.g.:  sudo apt-get install build-essential"
    exit 1
  fi
  cargo install --path "$SCRIPT_DIR" --force
  say "Installed (from source): ${CARGO_HOME:-$HOME/.cargo}/bin/ccat"
}

# --- run -------------------------------------------------------------------
if ! install_prebuilt; then
  install_from_source
fi

# --- PATH check ------------------------------------------------------------
if command -v ccat >/dev/null 2>&1; then
  say "ccat is on your PATH. Try:  ccat --help"
else
  warn "${INSTALL_DIR} is not on your PATH. Add it with:"
  printf '    echo '\''export PATH="%s:$PATH"'\'' >> ~/.bashrc && source ~/.bashrc\n' "$INSTALL_DIR"
fi

say "Done."
