#!/usr/bin/env bash
# Runs once after the container is created (see devcontainer.json).
# Installs the cargo tools and the script linters that docs/DEVELOPMENT.md lists. The toolchain
# components come from rust-toolchain.toml when cargo first runs here.
set -euo pipefail

cd "$(dirname "$0")/.."

cargo install cargo-insta --locked
cargo install cargo-llvm-cov --locked

# Linters and formatters for the Python, shell and PowerShell scripts.
python3 -m pip install --user uv
"$HOME/.local/bin/uv" tool install ruff==0.17.8
sudo apt-get update
sudo apt-get install -y shellcheck shfmt
pwsh -NoProfile -Command "Install-Module PSScriptAnalyzer -Scope CurrentUser -Force"

cargo build --workspace
python3 --version
cargo insta --version
cargo llvm-cov --version
"$HOME/.local/bin/uv" tool run ruff --version
shellcheck --version | head -n 2
shfmt --version
pwsh -NoProfile -Command "(Get-Module -ListAvailable PSScriptAnalyzer).Version.ToString()"

echo "Dev container ready. Run scripts/check.sh for the local checks."
echo "Live tests need the Anytype desktop app on the host; they cannot run in this container."
