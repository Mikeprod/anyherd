# Sourced by the VHS tapes in this folder, from the repository root:
#   source docs/media/demo-env.sh
# Makes `anyterm` run the debug build from this checkout. Rebuild it first:
#   cargo build -p anyterm
# On Windows the debug build is anyterm.exe, which the shell does not find by name.
anyterm() {
  "$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)/target/debug/anyterm.exe" "$@"
}
