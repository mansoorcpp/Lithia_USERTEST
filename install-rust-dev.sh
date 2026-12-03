#!/usr/bin/env bash



# run using 
# first command - chmod +x install-rust-dev.sh
# then ./install-rust-dev.sh

set -euo pipefail

if command -v apt-get >/dev/null 2>&1; then
  sudo apt-get update
  sudo apt-get install -y --no-install-recommends ca-certificates curl build-essential
elif command -v dnf >/dev/null 2>&1; then
  sudo dnf install -y curl gcc make
elif command -v pacman >/dev/null 2>&1; then
  sudo pacman -Syu --needed curl base-devel
else
  echo "Unsupported package manager. Install curl and a C compiler manually first." >&2
  exit 1
fi

if ! command -v rustup >/dev/null 2>&1; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile default --default-toolchain stable
fi

if [ -f "$HOME/.cargo/env" ]; then
  # shellcheck source=/dev/null
  source "$HOME/.cargo/env"
fi

rustup component add rustfmt clippy

rustc --version
cargo --version
cargo fmt --version


# git clone https://github.com/mansoorcpp/Lithia_USERTEST.git