# Troubleshooting

Messages are shown as Anyherd prints them. Find yours below.

## Connecting and pairing

**"no API key found for profile <name>. Run `anyherd auth` in a terminal to pair with Anytype, or set ANYHERD_API_KEY (default profile only)"**
Anyherd has no key for that profile, and it is not running in a terminal, so it cannot pair. Run the command it names in a terminal (`anyherd auth`, or `anyherd --profile <name> auth` for another profile). For the default profile you can instead set `ANYHERD_API_KEY`. See [Install and pair](install-and-pair.md).

**"no profile named <name>. Known profiles: ..."**
The `--profile` name is not in the configuration. The message lists the names that are. Check the spelling, or add a `[profiles.<name>]` table. See [Configuration](config.md#several-instances-profiles).

**"the profile name ... may use only letters, digits, '-' and '_'"** or **"the profile name \"default\" is reserved for [backend]"**
Rename the `[profiles.<name>]` table. See [Configuration](config.md#several-instances-profiles).

**"cannot reach Anytype at http://127.0.0.1:31009. Open the Anytype desktop app and try again."**
The desktop app is closed, or it listens somewhere else. Open it and unlock it. If you use another address, set `url` in [Configuration](config.md).

**"Anytype could not start pairing after 3 attempts"**
The app is open but did not answer. Make sure it is unlocked, and that no other pairing request from Anyherd is waiting for approval in it. Then run `anyherd auth` again.

**"Anytype did not accept that code"**
The code was wrong or the request expired. Approve the request in the app again, then run `anyherd auth` and type the new code.

**"the code must be exactly 4 digits"**
Type the four digits the app shows. You get a few tries.

**"no code was entered, so pairing was cancelled"**
The input ended before a code was typed. Run `anyherd auth` again.

**"lost the connection to Anytype"**
The app closed during pairing. Open it and run `anyherd auth` again.

**"cannot read API key file" or "cannot write"**
Check that the folder exists and that you can read and write it. For Windows, the default is `%USERPROFILE%\.config\anyherd\key`.

## Configuration

**"config.toml is not valid"**
The file is not valid TOML. A common cause is a missing quote around a value. Check the file against [Configuration](config.md).

**"config file ... does not exist"**
You passed `--config` with a path that is not there. Check the path.

**"[backend] has no api_version, so Anyherd uses the default ..."** (or `kind`)
This is a warning, and Anyherd runs. Add the line the message shows to the file it names, and the warning stops. See [Configuration](config.md#one-instance-the-backend-table).

**"default_profile at the top of the file is now default_profile in [settings]"**
This is a warning, and your default profile still works. Delete the old line, and make sure `[settings]` has the line the message shows, once. Or run `anyherd profile default <name>`, which does both.

**"the file has both default_profile at the top of the file ... and default_profile in [settings] ..., with different values"**
Anyherd does not choose between them. Delete the line at the top of the file.

**"[backend] has no url. Add it to the config file."** (or `prod`)
These two values have no default, because a wrong guess could reach the wrong Anytype instance. Add the value to the table the message names. See [Configuration](config.md#one-instance-the-backend-table).

**"This settings file has version 2, but Anyherd ... supports version 1"**
A newer Anyherd release wrote the file. Use that release or a newer one. The file was not changed.

**"[settings] has version = ..., which is not a whole number from 1"**
Set `version = 1` under `[settings]`.

**"backend.kind = ... is not supported"**
Only `kind = "http"` is accepted.

## Listing and filters

**"no space is named or has the id ..."**
The space name or id is wrong. Use `anyherd list` to see the names, or check the spelling.

**"more than one space is named ..."**
Two spaces share the name. Use the space's id.

**"no type matches the filter"**
A `type` term matched no type in any space. Check the type's key or name. Use `type=<key>` for an exact match.

**"`tag` filters need the API spike first"** (or `status`)
The filter bar and `anyherd list` refuse `tag` and `status` until they are supported. Remove the term. The terms that work are `type`, `name`, `space` and `archived`.

## Moves

**"this copies N objects ... Add --confirm N to run it."**
The command line needs the count from the plan. Run `--dry-run` first, then repeat the command with `--confirm N`.

**"N moved objects already have a copy in the target (same name and type). Move them from the TUI, which asks."**
The command line does not decide duplicates. Run the move in the app, where you can copy anyway, hold them out, or compare them.

**"the target must create N schema steps first"**
The target lacks a type or property. Run the move in the app, which asks you to approve it.

**"nothing to move: every object is already in the target, held out, or in the Bin"**
Nothing would be copied. Check the dry run's output for the reason.

**"the move stopped: ... The move log is at ..."**
The run failed part way. Nothing was deleted after the failure. Read the log and the message, then check the target and the source before you try again. Re-running a move skips the objects already copied.

**"no data folder: set XDG_DATA_HOME or HOME"**
Anyherd cannot find a folder for logs and backups, so it writes nothing. This is rare. Set `XDG_DATA_HOME` to a folder you can write to.

**"Answer the template first: m copies it as new, d drops it."** or **"Answer the default first: y makes it the default, n keeps the target's."**
Answer the question the copy screen asks. Other keys, Enter included, are refused until every template and default question is answered.

## The screen

**"Cannot reach Anytype. Open the Anytype desktop app, then press [r] to reload."**
The Spaces, Types and Objects panes show this when the desktop app is closed or does not answer at the address in [Configuration](config.md). Open the app, unlock it, and press `r`. Other read errors show their own text.

**My `q` key does not quit.**
That is intended. Press `ctrl+q`.

**A notice stays on screen.**
A notice stays until you press a key. Press any key to clear it.

**"(loading more)" in the status bar**
A large space is loaded page by page. Select all (`a`) and bulk actions wait until the list is complete.

## Still stuck

Note the exact message, what you did, and the move log path if one was printed. Check [Keys](keys.md) and [Moving objects between spaces](move.md) for the step you were on.
