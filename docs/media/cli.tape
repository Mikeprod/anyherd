# VHS tape: the command line. Record from the repository root:
#   vhs docs/media/cli.tape
# Uses only the scratch spaces (anyterm-test-source, anyterm-test-target). It runs
# list and a dry run only: nothing is written. Do not add a --confirm run here.
# The object ids are not typed: the dry run reads them from `anyherd list`, by name,
# so the tape still works after a restore gives an object a new id.
# Needs the two active demo tasks demo-move-alpha and demo-move-beta in the source space
# (see docs/media/README.md). Build the debug binary first (cargo build -p anyherd).
# Check the GIF before committing it.

Output docs/media/cli.gif

Set Shell "bash"
Set FontSize 15
Set Width 1500
Set Height 560
Set Theme "Catppuccin Mocha"
Set Padding 16
Set TypingSpeed 45ms

Sleep 2s
Hide
Type "source docs/media/demo-env.sh"
Enter
Type "clear"
Enter
Show

# Read-only: list the demo tasks of the scratch source space
Type "anyherd list --filter 'space:anyterm-test-source name:demo-move'"
Enter
Sleep 3s

# Dry run: the ids come from the list, piped in. Nothing is written
Type "anyherd list --filter 'space:anyterm-test-source name:demo-move' | anyherd move --from anyterm-test-source --to anyterm-test-target --ids-file - --dry-run"
Enter
Sleep 7s
