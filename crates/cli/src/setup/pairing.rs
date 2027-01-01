use super::*;

use std::io::{self, BufRead, Write};

use std::time::Duration;

use anyhow::{anyhow, bail, Result};

use anyherd_backend::{ApiKey, BackendError, Grant, Pairing};

use crate::config::Selected;

use super::permission_file::save_permission;

/// Pairs with the desktop app and saves a new key for `selected`, replacing its saved
/// one. The user must approve the request in the desktop app before the code appears,
/// so the approval step is explained before the prompt.
pub async fn pair_and_save(selected: &Selected) -> Result<ApiKey> {
    let path = key_path(selected)?;
    let url = selected.backend.url.as_str();
    let pairing = Pairing::new(url, &selected.backend.api_version)?;
    let challenge = start_challenge(&pairing, url).await?;

    eprintln!(
        "In the Anytype desktop app, approve the request from anyherd: choose the \
         spaces and permissions, then approve. The app then shows a 4-digit code."
    );
    let code = prompt_code(io::stdin().lock(), io::stderr())?;
    let paired = pairing
        .finish(&challenge, &code)
        .await
        .map_err(|error| finish_error(error, url))?;

    save_key(&path, &paired.key)?;
    if let Err(error) = save_permission(&path, &paired.grant.permission) {
        eprintln!(
            "The permission was not saved, so `anyherd profile list` cannot show it: {error:#}"
        );
    }
    eprintln!(
        "Saved a new API key to {} ({}).",
        path.display(),
        describe_grant(&paired.grant)
    );
    Ok(paired.key)
}

/// Asks Anytype to start pairing. Retries server errors, which the desktop app
/// sometimes returns for a moment, and then explains what to check.
pub(super) async fn start_challenge(pairing: &Pairing, url: &str) -> Result<String> {
    let mut attempt = 1;
    loop {
        match pairing.start(APP_NAME).await {
            Ok(challenge) => return Ok(challenge),
            Err(error) if error.is_server_error() && attempt < START_ATTEMPTS => {
                eprintln!(
                    "Anytype returned an error ({error}). Retrying, attempt {} of {START_ATTEMPTS}...",
                    attempt + 1
                );
                attempt += 1;
                tokio::time::sleep(RETRY_DELAY).await;
            }
            Err(error) => return Err(start_error(error, url)),
        }
    }
}

pub(super) fn start_error(error: BackendError, url: &str) -> anyhow::Error {
    if error.is_unreachable() {
        anyhow!("cannot reach Anytype at {url}. Open the Anytype desktop app and try again.")
    } else if error.is_server_error() {
        anyhow!(
            "Anytype could not start pairing after {START_ATTEMPTS} attempts ({error}). \
             Make sure the desktop app is open and unlocked, and that no other anyherd \
             request is waiting for approval in it. Then run `anyherd auth` again."
        )
    } else {
        anyhow!("Anytype refused to start pairing ({error}).")
    }
}

pub(super) fn finish_error(error: BackendError, url: &str) -> anyhow::Error {
    if error.is_rejected() {
        anyhow!(
            "Anytype did not accept that code ({error}). Approve the request in the \
             desktop app again, then run `anyherd auth` and type the code it shows."
        )
    } else if error.is_unreachable() {
        anyhow!(
            "lost the connection to Anytype at {url}. Check that the desktop app is still open."
        )
    } else {
        anyhow!("pairing failed ({error})")
    }
}

/// Asks for the code, allowing a few retries for a mistyped one. Ending input
/// before a code is typed cancels pairing.
pub(super) fn prompt_code(mut input: impl BufRead, mut output: impl Write) -> Result<String> {
    for attempt in 1..=CODE_ATTEMPTS {
        write!(
            output,
            "Enter the 4-digit code shown in the Anytype desktop app: "
        )?;
        output.flush()?;
        let mut line = String::new();
        if input.read_line(&mut line)? == 0 {
            bail!(
                "no code was entered, so pairing was cancelled. Approve the request in \
                 Anytype, then run `anyherd auth`."
            );
        }
        match validate_code(&line) {
            Ok(code) => return Ok(code),
            Err(error) if attempt < CODE_ATTEMPTS => {
                writeln!(output, "{error}. Please try again.")?;
            }
            Err(error) => return Err(error),
        }
    }
    bail!("no valid code was entered")
}

/// The desktop app shows exactly four ASCII digits (`docs/API-NOTES.md`).
pub fn validate_code(raw: &str) -> Result<String> {
    let trimmed = raw.trim();
    if trimmed.len() == 4 && trimmed.bytes().all(|byte| byte.is_ascii_digit()) {
        Ok(trimmed.to_owned())
    } else {
        bail!("the code must be exactly 4 digits")
    }
}

pub(super) fn describe_grant(grant: &Grant) -> String {
    let permission = if grant.permission.is_empty() {
        "unknown permission"
    } else {
        grant.permission.as_str()
    };
    let scope = if grant.all_spaces {
        "all spaces"
    } else {
        "selected spaces"
    };
    format!("{permission}, {scope}")
}

/// Tries to start pairing this many times when Anytype answers with a server error.
pub(super) const START_ATTEMPTS: u32 = 3;

pub(super) const RETRY_DELAY: Duration = Duration::from_secs(2);

/// How many times the user may retype a code that is not four digits.
pub(super) const CODE_ATTEMPTS: u32 = 3;
