# anyherd user guide

anyherd has two ways to work with your Anytype spaces:

- **The terminal app** (`anyherd`): browse, filter, select and edit objects on screen, and move objects between spaces.
- **The command line** (`anyherd list`, `anyherd move`, `anyherd auth`): print objects, plan a move, or run one from a script.

Read in this order the first time:

1. [Install and pair](install-and-pair.md): build anyherd and connect it to Anytype.
2. [Configuration](config.md): optional settings, and where files are kept.
3. [The terminal app](tui.md): the screen, the panes and what they show.
4. [Keys](keys.md): every key, in one table.
5. [Filters](filters.md): how to narrow the list.
6. [Moving objects between spaces](move.md): the most careful part of anyherd. Read it before you move anything.

Reference:

- [Command line](cli.md)
- [Troubleshooting](troubleshooting.md)
- [Glossary](glossary.md)

## Before you change anything

anyherd changes your Anytype data only when you confirm it. Some actions can be undone in Anytype's Bin, and some cannot. The guide marks each one. A move always takes a backup of the objects it will touch before it writes anything.

## Where things are on screen

Examples in this guide show Windows paths first, then Linux and macOS. Commands are shown for PowerShell and for a Unix shell where they differ.
