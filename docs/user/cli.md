# Command line

`anyherd` with no command opens the terminal app. The commands below are for scripts and for quick checks.

Every command reads the same key and configuration as the app. See [Install and pair](install-and-pair.md) and [Configuration](config.md). A warning about the configuration is printed to stderr, starting with `warning:`.

```
anyherd [--config <FILE>] [-p, --profile <NAME>] [command]
```

`--profile`, or `-p` for short, chooses one of the profiles in the configuration, such as `test` or `prod`. Without it, the configuration's `default_profile` is used. If `default_profile` is not set, `[backend]` is used. See [Configuration](config.md#several-instances-profiles).

| Command | What it does |
|---|---|
| *(none)* | Open the terminal app |
| `auth` | Pair with the Anytype desktop app and save a new key |
| `list` | Print the objects that match a filter |
| `move` | Plan or run a move of objects to another space |
| `profile list` | Show the configured profiles, their URL, whether each is prod, what its key may do, and whether a key is saved |
| `profile add` | Add a profile to the configuration and pair it |
| `profile default` | Choose the profile used without `--profile` |
| `profile prod` | Mark an existing profile as prod, or unmark it with `--off` |
| `profile remove` | Remove a profile from the configuration |

Run `anyherd --help` or `anyherd <command> --help` for the same information in the terminal.

## `anyherd auth`

Pairs with the desktop app and saves a new key, even if one is saved already. The key is never printed. See [Install and pair](install-and-pair.md).

## `anyherd profile list`

```
anyherd profile list
```

Prints one row per profile in the configuration: its name, URL, whether it is `prod`, what its key may do, and whether its key is saved. The `*` marks the profile used without `--profile`. The command reads the configuration and key files only, and makes no request to Anytype. A key is never printed.

```
  NAME     URL                     PROD  ACCESS          KEY
* default  http://127.0.0.1:31009  no    read and write  saved
  test     http://127.0.0.1:31012  no    -               missing (run anyherd --profile test auth)
```

**ACCESS** is `read` or `read and write`: what you allowed when you paired the profile. It is the same for every space the key can use. It shows `unknown` for a profile that was paired before Anyherd saved this, for a key file you replaced by hand, and for a key from `ANYHERD_API_KEY`. Pair again with `anyherd --profile <name> auth` to save it. The app always reads the current permission of each space from Anytype.

A key that comes from `ANYHERD_API_KEY` counts as saved for the default profile. A missing key is fixed with `anyherd --profile <name> auth`. See [Configuration](config.md#several-instances-profiles).

## `anyherd profile add`

```
anyherd profile add <NAME> [--url <URL>] [--prod] [--no-pair]
```

Adds a `[profiles.<NAME>]` table to the configuration file, then pairs the profile with Anytype. The rest of the file is kept as it is, including its comments.

| Option | Meaning |
|---|---|
| `<NAME>` | The profile's name: letters, digits, `-` and `_`. `default` is a reserved profile name. |
| `--url` | The Anytype server. Without it, the new profile takes the `url` of `[backend]`. The desktop app is `http://127.0.0.1:31009`; the headless server is `http://127.0.0.1:31012`. |
| `--prod` | Marks the profile as real data. Switching to it in the app asks for its name. |
| `--no-pair` | Only writes the table. Pair later with `anyherd --profile <NAME> auth`. |

Pairing needs a terminal and the Anytype app open, as `anyherd auth` does. If pairing does not finish, the table is kept and the message says how to pair again. A name that already exists is refused, and nothing is written.

```sh
anyherd profile add test --url http://127.0.0.1:31012
```

## `anyherd profile default`

```
anyherd profile default <NAME>
```

Makes the profile the one used without `--profile`. It sets `default_profile` under `[settings]` in the configuration, and removes an old `default_profile` line at the top of the file. `default` means `[backend]`. A name that is not a profile is refused.

## `anyherd profile prod`

```
anyherd profile prod <NAME> [--off]
```

Sets `prod = true` in the profile's table, so switching to it in the app asks for its name first. `--off` sets `prod = false`. The profile must already exist; `profile add --prod` marks a new one. `default` is refused, because it is the `[backend]` table. Set its `prod` flag in the configuration file.

## `anyherd profile remove`

```
anyherd profile remove <NAME> [--delete-key]
```

Removes the profile's table from the configuration. If the profile was the default, `default_profile` is removed too, so `[backend]` is used again. `[backend]` itself cannot be removed; edit it in the file.

The profile's key file is kept, and the message names it. `--delete-key` deletes the key file as well. That cannot be undone, so use it only when you are sure the key is not needed.

If the profile was already removed from the configuration, `anyherd profile remove <NAME> --delete-key` still deletes its key file, but only the default one, `key_<NAME>` next to the configuration. A key file set with `key_file` in the removed table cannot be found this way, so delete it by hand. Without `--delete-key` the command refuses and names the file. `default` cannot be used this way; its key is `key`.

## `anyherd list`

```
anyherd list [--filter <FILTER>]
```

Prints one line per object, across all spaces. Each line has three tab-separated fields: space name, object id, object name.

```
Work<TAB>obj-id-1<TAB>Write the spike
Personal<TAB>obj-id-2<TAB>Groceries
```

- `--filter` takes a filter in the app's syntax. Without it, every object is listed. See [Filters](filters.md).
- A type term is looked up in each space. A space without that type is skipped. If no space has the type, the command fails.
- `archived` lists each space's Bin.

Example:

```sh
anyherd list --filter "type:task -archived"
```

## `anyherd move`

```
anyherd move --from <SPACE> --to <SPACE> [--dry-run]
anyherd move --from <SPACE> --to <SPACE> --confirm <N> [--permanent] <OBJECT-ID>...
anyherd move --from <SPACE> --to <SPACE> [--dry-run] --ids-file <PATH|->
```

Moves the objects you name, and the objects they link to, from one space to another. Read [Moving objects between spaces](move.md) first.

| Option | Meaning |
|---|---|
| `--from` | The source space, by name or id. Required. |
| `--to` | The target space, by name or id. Required. |
| `<OBJECT-ID>...` | One or more object ids. Each must be in the source space. Get them from `anyherd list`. Optional when `--ids-file` is given. |
| `--ids-file <PATH>` | Read object ids from a file, or from stdin with `-`. A line is an id, or a row of `anyherd list` (space, id, name). Rows of other spaces are skipped, and the dry run says how many. Lines starting with `#` are comments. |
| `--dry-run` | Print the plan and write nothing. Creates nothing and never writes. |
| `--show-ids` | With `--dry-run`, show object ids next to the names in the plan. |
| `--confirm <N>` | Run the move. `N` must equal the number of objects the plan would move. |
| `--permanent` | Delete the originals for good instead of archiving them into the source Bin. Use with `--confirm`. |

A space name must be unique. If two spaces share a name, use the space's id.

### Plan first

Always run the dry run first:

```sh
anyherd move --from Work --to Personal --dry-run obj-id-1 obj-id-2
```

The output starts with a verdict on one line:

- **Ready**: how many objects the move copies, and the `--confirm` count to run it with.
- **Blocked**: the command line cannot run this move. The lines under "What blocks it" say why: a moved object would duplicate one already in the target, or the target must create a type or property first. Run the move from the app, which asks.
- **Nothing to move**: every object is already in the target, held out, or in the Bin.

Then, when there is something to report:

- **Will move**: a table of each object's name, type and why it is in the plan (selected, or linked from which object).
- **Held since it already exists, not uploaded**: moved files that the target already holds with the same contents. They are not uploaded, and the copy points at the target's file. They are in the count above and do not block the move.
- **Held out**: objects whose type cannot be created in the target, with the reason.
- **Notes**: rows of other spaces skipped from `--ids-file`; objects already in the target; objects in the source Bin, which are never moved; and links to objects no space can read, which the copy keeps as plain text.

Sections with nothing to report are left out. The ids are left out too; add `--show-ids` to show them next to the names, in the table and in the notes.

### Run the move

The run needs the exact count from the plan:

```sh
anyherd move --from Work --to Personal --confirm 2 obj-id-1 obj-id-2
```

If `--confirm` is missing or wrong, the command writes nothing and lists the objects it would move, with the count to pass.

### Pick the objects with a pipe

Instead of copying ids, pipe `anyherd list` into the move. Rows of other spaces are skipped, so you can list everything and move only the source's objects:

```powershell
anyherd list --filter "type:task" | anyherd move --from Work --to Personal --ids-file - --dry-run
```

Then run the same command with `--confirm N` in place of `--dry-run`, using the count from the plan. A file works too: save the list to a file, delete the lines you do not want, and pass `--ids-file picked.txt`.

The move refuses two cases, because the command line cannot answer them. The dry run reports them as "Blocked":

- A moved object would duplicate one already in the target. Move it from the app, which asks.
- The target must create a type or a property first. The app creates them after you approve.

A mention or body link to an object that no space can read, or that was deleted for good, is dropped from the copy, as it is in the app. The copy keeps the text. The dry run lists these under "Notes".

When the run finishes, it prints how many of the planned objects were copied, and how many were already in the target (a reused file, not uploaded), the link counts, what happened to the originals, the move log path and the backup path. The backup is written before anything changes. See [Moving objects between spaces](move.md).

## Exit status

The commands exit with an error status when they fail, and print the reason. A failed move says where its log is.
