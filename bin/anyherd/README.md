<h1>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/Mikeprod/anyherd/main/docs/media/brand/anyherd-lockup-white.svg">
    <img src="https://raw.githubusercontent.com/Mikeprod/anyherd/main/docs/media/brand/anyherd-lockup-ink.svg" alt="Anyherd" width="300">
  </picture>
</h1>

**Round up your Anytype objects.** Browse, filter, bulk-edit and move [Anytype](https://anytype.io) objects between spaces, from your terminal.

Unofficial. Not affiliated with Anytype.

![The terminal app: browse, filter, select, and open the move review](https://raw.githubusercontent.com/Mikeprod/anyherd/main/docs/media/tui.gif)

## Install

You need the Anytype desktop app running on the same computer, and Rust (stable, from [rustup](https://rustup.rs)).

```sh
cargo install anyherd
```

Prebuilt binaries for Linux, macOS and Windows are on the [releases page](https://github.com/Mikeprod/anyherd/releases).

## Quick start

```sh
anyherd auth        # approve the request in the Anytype app, then type the 4-digit code
anyherd             # open the terminal app
```

In the app, press `?` for every key. On the command line:

```sh
anyherd list --filter "type:task -archived"
anyherd move --from Work --to Personal --dry-run obj-id-1 obj-id-2
```

The dry run changes nothing. Run the move again with `--confirm <N>`, the count the dry run prints, to do it.

## Safe by design

- **Dry run first.** A move with no `--confirm` writes nothing. In the app, you review the whole plan first.
- **A backup before any copy.** If it cannot be written and checked, no object is copied or removed.
- **Every copy is checked** against its original before the original is touched.
- **The Bin, not deletion.** `anyherd move` archives the originals in the Bin, where you can restore them. In the app you choose what happens to them. Deleting for good needs a typed count.

Read [Moving objects between spaces](https://github.com/Mikeprod/anyherd/blob/main/docs/user/move.md) before your first move, and try it in a test space.

## Documentation

- [User guide](https://github.com/Mikeprod/anyherd/blob/main/docs/user/index.md)
- [Keys](https://github.com/Mikeprod/anyherd/blob/main/docs/user/keys.md)
- [Filters](https://github.com/Mikeprod/anyherd/blob/main/docs/user/filters.md)
- [Command line](https://github.com/Mikeprod/anyherd/blob/main/docs/user/cli.md)
- [Configuration](https://github.com/Mikeprod/anyherd/blob/main/docs/user/config.md)
- [Troubleshooting](https://github.com/Mikeprod/anyherd/blob/main/docs/user/troubleshooting.md)
- [Changelog](https://github.com/Mikeprod/anyherd/blob/main/CHANGELOG.md)
- [Source code and contributing](https://github.com/Mikeprod/anyherd)

## Licence

[MIT](https://github.com/Mikeprod/anyherd/blob/main/LICENSE). Unofficial. Not affiliated with Anytype.

Made by [Mikeprod](https://github.com/Mikeprod).
