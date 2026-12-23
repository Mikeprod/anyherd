# VHS tape: the terminal app. Record from the repository root:
#   vhs docs/media/tui.tape
# Runs on the default profile, whose Spaces pane lists only the two scratch spaces
# (anyherd-test-source, anyherd-test-target). The keys used write nothing: browse,
# filter, select, open the move review and cancel it with Escape, then quit.
# Needs the live fixtures in the source space (scripts/live-fixtures.sh).
# Build the debug binary first (cargo build -p anyherd). Check the GIF before committing it.

Output docs/media/tui.gif

Set Shell "bash"
Set FontSize 15
Set Width 1300
Set Height 640
Set Theme "Catppuccin Mocha"
Set Padding 16
Set TypingSpeed 60ms

Hide
Type "source docs/media/demo-env.sh"
Enter
Type "clear"
Enter
Show

Type "anyherd"
Enter
Sleep 3000ms

# Browse: move down the objects, scroll the preview
Type "j"
Sleep 700ms
Type "j"
Sleep 700ms
Type "k"
Sleep 400ms
Tab
Sleep 400ms
Type "j"
Sleep 500ms

# Filter the list
Tab
Type "/"
Sleep 300ms
Type "name:fixture"
Enter
Sleep 1500ms

# Select two objects
Type " "
Sleep 300ms
Type "j"
Type " "
Sleep 800ms

# Open the move review for the selection, then cancel it
Type "m"
Sleep 1800ms
Escape
Sleep 600ms

Type "?"
Sleep 1500ms
Type "?"
Sleep 300ms

Ctrl+Q
Sleep 500ms
