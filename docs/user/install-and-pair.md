# Install and pair

## What you need

- The **Anytype desktop app**, open and unlocked on the same computer as anyterm. anyterm connects to it at `http://127.0.0.1:31009` by default.
- The **Rust toolchain** (from [rustup.rs](https://rustup.rs)), to build anyterm from the source in this repository.

You can install anyterm from crates.io with `cargo install anyterm`, or download a prebuilt binary from the [latest release](https://github.com/Mikeprod/anyterm/releases). The steps below build it from source.

## Build and install

From the root of the repository:

**Windows (PowerShell)**

```powershell
cargo install --path bin\anyterm
```

**Linux and macOS**

```sh
cargo install --path bin/anyterm
```

This puts the `anyterm` program in Cargo's bin folder (`%USERPROFILE%\.cargo\bin` on Windows, `~/.cargo/bin` elsewhere). Open a new terminal afterwards, so the folder is on your path.

Check it works:

```sh
anyterm --version
```

## Pair with Anytype

anyterm needs an API key. You get one by pairing with the desktop app once.

1. Run:

   ```sh
   anyterm auth
   ```

2. anyterm asks Anytype to start pairing. In the Anytype desktop app, approve the request from anyterm. Choose which spaces it may use and what it may do, then approve.
3. The app shows a **4-digit code**. Type it in the terminal and press Enter.

anyterm saves the key and says where. The key is never printed on screen.

You may see these messages:

- **"Enter the 4-digit code shown in the Anytype desktop app"**: type the code from the app.
- **"Anytype did not accept that code"**: approve the request in the app again, then run `anyterm auth` and type the new code.
- **"cannot reach Anytype"**: open the desktop app and try again.

`anyterm auth` always pairs again and replaces the saved key. Use it when you want a new key or when the old one stops working.

## Where the key is kept

| Platform | Default key file |
|---|---|
| Windows | `%USERPROFILE%\.config\anyterm\key` |
| Linux and macOS | `~/.config/anyterm/key`, or `$XDG_CONFIG_HOME/anyterm/key` when that variable is set |

You can point anyterm to another file with `key_file` in the configuration. See [Configuration](config.md).

On Linux and macOS the key file is readable only by you. On Windows the file takes the permissions of your user profile, so no extra step is needed for it to stay private.

## Using an environment variable instead

If you set `ANYTERM_API_KEY`, anyterm uses that value and ignores the key file of the default profile. This is useful in scripts. A blank value is ignored. The variable applies only to the default profile: a profile chosen with `--profile` or with `p` in the app always uses its own key file. See [Configuration](config.md#several-instances-profiles).

**Windows (PowerShell, this session only)**

```powershell
$env:ANYTERM_API_KEY = "your-key"
```

**Linux and macOS**

```sh
export ANYTERM_API_KEY="your-key"
```

## First run without a key

If you run `anyterm` and no key is saved, anyterm starts pairing on its own, but only in an interactive terminal. In a script it stops with: "no API key found for profile default. Run `anyterm auth` in a terminal to pair with Anytype, or set ANYTERM_API_KEY (default profile only)." For another profile the message names its command instead, for example `anyterm --profile test auth`.
