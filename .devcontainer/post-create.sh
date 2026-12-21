#!/usr/bin/env bash
# Runs once after the container is created (see devcontainer.json).
# Installs the two cargo tools that docs/DEVELOPMENT.md lists. The toolchain
# components come from rust-toolchain.toml when cargo first runs here.
set -euo pipefail

cd "$(dirname "$0")/.."

cargo install cargo-insta --locked
cargo install cargo-llvm-cov --locked

cargo build --workspace
python3 --version
cargo insta --version
cargo llvm-cov --version

echo "Dev container ready. Run scripts/check.sh for the local checks."
echo "Live tests need the Anytype desktop app on the host; they cannot run in this container."
