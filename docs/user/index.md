# Anyherd user guide

![Anyherd: Round up your Anytype objects.](../media/brand/anyherd-banner.svg)

Browse, filter, bulk-edit and move Anytype objects between spaces, from your terminal.

Unofficial. Not affiliated with Anytype.

Anyherd has two ways to work with your Anytype spaces:

- **The terminal app** (`anyherd`): browse, filter, select and edit objects on screen, and move objects between spaces.
- **The command line** (`anyherd list`, `anyherd move`, `anyherd auth`): print objects, plan a move, or run one from a script.

Read in this order the first time:

1. [Install and pair](install-and-pair.md): build Anyherd and connect it to Anytype.
2. [Configuration](config.md): optional settings, and where files are kept.
3. [The terminal app](tui.md): the screen, the panes and what they show.
4. [Keys](keys.md): every key, in one table.
5. [Filters](filters.md): how to narrow the list.
6. [Moving objects between spaces](move.md): the most careful part of Anyherd. Read it before you move anything.

Reference:

- [Command line](cli.md)
- [Troubleshooting](troubleshooting.md)
- [Glossary](glossary.md)

## Before you change anything

Anyherd changes your Anytype data only when you confirm it. Some actions can be undone in Anytype's Bin, and some cannot. The guide marks each one. A move always takes a backup of the originals before it copies or removes any object.

## Where things are on screen

Examples in this guide show Windows paths first, then Linux and macOS. Commands are shown for PowerShell and for a Unix shell where they differ.
