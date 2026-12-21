# VHS tape: the complete move workflow in the terminal app. Record from the repository root:
#   vhs docs/media/move.tape
# THIS WRITES to the scratch spaces. It copies two demo tasks from anyterm-test-source to
# anyterm-test-target, and archives the originals into the source Bin ("Move and bin").
# Needs two active tasks named demo-move-alpha and demo-move-beta in anyterm-test-source,
# and build the debug binary first (cargo build -p anyterm). Run it once per set of demo tasks.
# Afterwards, restore the originals from the source Bin (R) and remove the copies in the target.

Output docs/media/move.gif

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

Type "anyterm"
Enter
Sleep 2500ms

# 1. Select: filter the list, then select the two demo tasks
Tab
Type "/"
Type "name:demo-move"
Enter
Sleep 1200ms
Type " "
Sleep 300ms
Type "j"
Type " "
Sleep 1000ms

# 2. Start the move and choose the target space
Type "m"
Sleep 1500ms
Enter
Sleep 1500ms

# 3. Review the dependencies (none here), then continue
Enter
Sleep 2000ms

# 4. Copy screen: choose move (archive the originals), type the count, start the run
Type "m"
Sleep 1200ms
Type "2"
Sleep 600ms
Enter
Sleep 5000ms

# 5. Done: quit
Ctrl+Q
Sleep 500ms
