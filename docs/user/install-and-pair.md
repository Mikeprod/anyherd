# Install and pair

## What you need

- The **Anytype desktop app**, open and unlocked on the same computer as Anyherd. Anyherd connects to it at `http://127.0.0.1:31009` by default.
- The **Rust toolchain** (from [rustup.rs](https://rustup.rs)), to build Anyherd from the source in this repository.

You can install Anyherd from crates.io with `cargo install anyherd`, or download a prebuilt binary from the [latest release](https://github.com/Mikeprod/anyherd/releases). The steps below build it from source.

## Build and install

From the root of the repository:

**Windows (PowerShell)**

```powershell
cargo install --path bin\anyherd
```

**Linux and macOS**

```sh
cargo install --path bin/anyherd
```

This puts the `anyherd` program in Cargo's bin folder (`%USERPROFILE%\.cargo\bin` on Windows, `~/.cargo/bin` elsewhere). Open a new terminal afterwards, so the folder is on your path.

Check it works:

```sh
anyherd --version
```

## Pair with Anytype

Anyherd needs an API key. You get one by pairing with the desktop app once.

1. Run:

   ```sh
   anyherd auth
   ```

2. Anyherd asks Anytype to start pairing. In the Anytype desktop app, approve the request from Anyherd. Choose which spaces it may use and what it may do, then approve.
3. The app shows a **4-digit code**. Type it in the terminal and press Enter.

Anyherd saves the key and says where. The key is never printed on screen.

You may see these messages:

- **"Enter the 4-digit code shown in the Anytype desktop app"**: type the code from the app.
- **"Anytype did not accept that code"**: approve the request in the app again, then run `anyherd auth` and type the new code.
- **"cannot reach Anytype"**: open the desktop app and try again.

`anyherd auth` always pairs again and replaces the saved key. Use it when you want a new key or when the old one stops working.

## Where the key is kept

| Platform | Default key file |
|---|---|
| Windows | `%USERPROFILE%\.config\anyherd\key` |
| Linux and macOS | `~/.config/anyherd/key`, or `$XDG_CONFIG_HOME/anyherd/key` when that variable is set |

You can point Anyherd to another file with `key_file` in the configuration. See [Configuration](config.md).

On Linux and macOS the key file is readable only by you. On Windows the file takes the permissions of your user profile, so no extra step is needed for it to stay private.

## Using an environment variable instead

If you set `ANYHERD_API_KEY`, Anyherd uses that value and ignores the key file of the default profile. This is useful in scripts. A blank value is ignored. The variable applies only to the default profile: a profile chosen with `--profile` or with `p` in the app always uses its own key file. See [Configuration](config.md#several-instances-profiles).

**Windows (PowerShell, this session only)**

```powershell
$env:ANYHERD_API_KEY = "your-key"
```

**Linux and macOS**

```sh
export ANYHERD_API_KEY="your-key"
```

## First run without a key

If you run `anyherd` and no key is saved, Anyherd starts pairing on its own, but only in an interactive terminal. In a script it stops with: "no API key found for profile default. Run `anyherd auth` in a terminal to pair with Anytype, or set ANYHERD_API_KEY (default profile only)." For another profile the message names its command instead, for example `anyherd --profile test auth`.

## Headless Anytype server (optional)

Anyherd can also talk to Anytype's headless server, on its own port, instead of the desktop app. How to install and run the server is in the [anytype-cli](https://github.com/anyproto/anytype-cli) documentation. Set the profile's `url` to the server's HTTP API address, as in the [configuration example](config.md#example).

## Coming from anyterm

Anyherd was called anyterm before version 0.2.0. It does not read anyterm's folders or variables, so move them once, **before you run `anyherd` for the first time**. The commands do not replace an `anyherd` folder that already exists: they say so and leave both folders as they are.

**Windows (PowerShell)**

```powershell
foreach ($base in "$HOME\.config", "$HOME\.local\share") {
    if (Test-Path "$base\anyherd") { Write-Warning "$base\anyherd already exists, not moved" }
    elseif (Test-Path "$base\anyterm") { Rename-Item "$base\anyterm" anyherd }
}
```

**Linux and macOS**

```sh
for base in "${XDG_CONFIG_HOME:-$HOME/.config}" "${XDG_DATA_HOME:-$HOME/.local/share}"; do
    if [ -e "$base/anyherd" ]; then echo "$base/anyherd already exists, not moved"
    elif [ -d "$base/anyterm" ]; then mv "$base/anyterm" "$base/anyherd"
    fi
done
```

The first folder holds the configuration and the API keys, the second the move logs and the backups. Then:

- If `config.toml` has a `key_file` that names the `anyterm` folder, change it to `anyherd`.
- If you set `ANYTERM_API_KEY`, set `ANYHERD_API_KEY` instead.
- Remove the old program with `cargo uninstall anyterm`, if you installed it with Cargo.

The saved key keeps its value, so you should not need to pair again. Anytype may still list it under the name anyterm, until you pair again with `anyherd auth`.
