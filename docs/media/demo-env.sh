# Sourced by the VHS tapes in this folder, from the repository root:
#   source docs/media/demo-env.sh
# Makes `anyherd` run the debug build from this checkout. Rebuild it first:
#   cargo build -p anyherd
# On Windows the debug build is anyherd.exe, which the shell does not find by name.
anyherd() {
    "$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)/target/debug/anyherd.exe" "$@"
}
