# Configuration

Anyherd creates its configuration file on the first run, in the default location below. The file holds every value Anyherd needs, each with a comment that says what it does. If `kind` or `api_version` is missing, Anyherd uses a default and shows a warning. If `url` or `prod` is missing, Anyherd stops with an error that names it, because a wrong guess could reach the wrong Anytype instance. Edit the file to change a value, or to talk to more than one Anytype instance (for example a test instance and a real one). The API key is not in this file: `anyherd auth` saves it in the key file.

## Where the file is

| Platform | Default file |
|---|---|
| Windows | `%USERPROFILE%\.config\anyherd\config.toml` |
| Linux and macOS | `~/.config/anyherd/config.toml`, or `$XDG_CONFIG_HOME/anyherd/config.toml` when that variable is set |

To use another file, start Anyherd with `--config`:

```sh
anyherd --config path/to/config.toml
```

If you name a file that does not exist, Anyherd stops with an error. If the default file does not exist, Anyherd writes it with the values shown in the first-run file, and then uses them. An existing file is never overwritten. If the default file cannot be written, Anyherd stops with an error. An empty file, or a file without `url` or `prod`, also stops Anyherd with an error that names the table and the value.

## The `[settings]` table

```toml
[settings]
version = 1
default_profile = "test"
```

| Key | Required | Meaning |
|---|---|---|
| `version` | no | The version of the file's format. Anyherd manages it, so do not change it. A file without it, such as one from Anyherd 0.2, has version 1. |
| `default_profile` | no | The profile used when `--profile` is not given. Without it, `[backend]` is used. It must name a `[profiles.<name>]` table, or be `"default"` for `[backend]`. |

Anyherd 0.2 had `default_profile` at the top of the file, above the first table. That still works, with a warning that shows the line to put under `[settings]`. If the file has it in both places with different values, Anyherd stops with an error that names both. `anyherd profile default <name>` writes it under `[settings]` and removes the old line.

Anyherd 0.2 does not read `[settings]`. If you go back to 0.2, move `default_profile` to the top of the file again. Otherwise 0.2 uses `[backend]`. It also needs `kind` and `api_version` in `[backend]`.

### A file from a newer release

If the file has a newer version than Anyherd supports, Anyherd stops and leaves the file unchanged. Use a newer Anyherd release.

If a later release needs a newer version of the file, it asks before it changes anything. It keeps the old file next to the new one, as `config.toml.v1.bak`. If you say no, or if it is not running in a terminal and cannot ask, it leaves the file unchanged and names the last release that supports it. No file needs this today.

## One instance: the `[backend]` table

Without profiles, `[backend]` is the only instance. It is the profile called `default`:

```toml
[backend]
kind = "http"
url = "http://127.0.0.1:31009"
api_version = "2025-11-08"
prod = false
```

| Key | Required | Meaning |
|---|---|---|
| `kind` | no | Unset: `"http"`, with a warning. The only value accepted in this version is `"http"`. Any other value stops Anyherd with an error. |
| `url` | yes | Where the Anytype desktop app listens. Set `http://127.0.0.1:31009` unless Anytype uses another address. |
| `api_version` | no | The API version Anyherd asks for. Unset: `2025-11-08`, the version this release is built for, with a warning. Change it only if Anytype asks you to. |
| `prod` | yes | `false` or `true`. `true` marks the profile as the real data. In the app, switching to it asks for its name first. See below. |
| `key_file` | no | The file the API key is read from and saved to. Unset: `key`, next to the config file. `~/` is expanded. |

The warning for a missing value names the table, the key and the default, and shows the line to add to the file. It appears at each start until you add the line. A command prints it to stderr, so its output does not change. The app shows it in the status bar until you press a key. Anyherd never writes the default to the file.

## Several instances: profiles

Each Anytype instance issues its own API key, so each profile needs its own key file. Add a `[profiles.<name>]` table for each one.

A profile takes `url`, `kind`, `api_version` and `prod` from `[backend]` unless it sets them itself. So a profile only needs the values that differ from `[backend]`. Its `key_file` is never taken from `[backend]`, so each profile keeps its own key.

```toml
[settings]
version = 1
default_profile = "prod"

[profiles.test]
url = "http://127.0.0.1:31012"

[profiles.prod]
url = "http://127.0.0.1:31009"
prod = true
```

| Setting | Meaning |
|---|---|
| `default_profile` | The profile used when `--profile` is not given. See [The `[settings]` table](#the-settings-table). |
| `[profiles.<name>]` | One more profile. It sets the values that differ from `[backend]`; the rest are inherited. The name may use letters, digits, `-` and `_`. `default` is a reserved profile name. |
| `prod = true` | In the app, switching to this profile asks you to type its name first. |

Choose a profile on the command line with `--profile` (or `-p`), and switch in the app with `p`:

```sh
anyherd --profile test list --filter "type:task"
anyherd --profile prod auth
```

`--profile default` means `[backend]`, even when `default_profile` names another profile.

### Key files for profiles

When a profile has no `key_file`, its key is saved next to the config file:

| Profile | Key file |
|---|---|
| `default` (`[backend]`) | `<config folder>/key` |
| any other | `<config folder>/key_<name>`, for example `key_test` |

Pair each profile once, with `anyherd --profile <name> auth`. A profile without a saved key is listed in the app, marked `(no key)`, and cannot be switched to until it is paired.

Pairing also writes `<key file>.permission`, for example `key_test.permission`. It holds what you allowed, `read` or `readwrite`, for `anyherd profile list`. It is not a secret.

The app opens every profile that has a saved key when it starts. It does not pair a second one on start-up.

## Environment variables

| Variable | Effect |
|---|---|
| `ANYHERD_API_KEY` | The API key of the default profile, used before its key file. It does not apply to any other profile, so a profile named with `--profile` always uses its own key file. See [Install and pair](install-and-pair.md). |
| `XDG_CONFIG_HOME` | Changes the configuration folder on Linux and macOS. |
| `XDG_DATA_HOME` | Changes the folder for move logs and backups. See [Moving objects between spaces](move.md#where-the-logs-and-backups-are). |

Other tables in the file, such as `[ui]`, are ignored.

## Example

Use the headless Anytype server instead of the desktop app, on its own port. How to start it is in [Headless Anytype server](install-and-pair.md#headless-anytype-server-optional). Every value is still set; only the URL differs from the desktop setup:

```toml
[backend]
kind = "http"
url = "http://127.0.0.1:31012"
api_version = "2025-11-08"
prod = false
```
