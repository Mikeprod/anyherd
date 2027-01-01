use std::io::IsTerminal;
use std::path::{Path, PathBuf};

use anyherd_backend::HttpBackend;
use anyherd_cli::config::{self, migrate, Config, Selected};
use anyherd_cli::{list, move_cmd, profile_edit, profiles, setup};
use anyhow::{Context, Result};
use clap::{Parser, Subcommand};

/// Terminal UI for Anytype.
#[derive(Debug, Parser)]
#[command(name = "anyherd", version, about)]
struct Cli {
    /// Path to config.toml. Defaults to $XDG_CONFIG_HOME/anyherd/config.toml.
    #[arg(long)]
    config: Option<PathBuf>,

    /// The profile to use: its exact name, or `default`. Without it, the config's
    /// default profile is used.
    #[arg(short, long, global = true)]
    profile: Option<String>,

    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Pair with the Anytype desktop app and save a new API key, even if one exists.
    Auth,
    /// Print the objects that match a filter, across all spaces. One line each:
    /// space name, object id and object name, tab-separated.
    List {
        /// Only objects matching the filter are listed, e.g. `type:task -archived`.
        /// Empty (default) lists everything.
        #[arg(long, default_value = "", hide_default_value = true)]
        filter: String,
    },
    /// Manage the profiles in config.toml: list them, add one, choose the default, or
    /// remove one. Each profile is one Anytype instance with its own key.
    Profile {
        #[command(subcommand)]
        action: ProfileAction,
    },
    /// Move objects to another space. The originals are archived into the source
    /// Bin after every copy verifies. `--dry-run` prints the plan and writes nothing.
    /// A run needs `--confirm` with the number of objects, as the TUI does.
    Move {
        /// The source space, by name or id.
        #[arg(long)]
        from: String,
        /// The target space, by name or id.
        #[arg(long)]
        to: String,
        /// Print the plan and write nothing.
        #[arg(long)]
        dry_run: bool,
        /// Show object ids in the dry run's tables and notes, next to the names.
        #[arg(long)]
        show_ids: bool,
        /// Delete the originals for good instead of archiving them into the source
        /// Bin. Nothing is left to restore. The backup is still taken first.
        #[arg(long)]
        permanent: bool,
        /// The number of objects the run moves. Must match the plan.
        #[arg(long)]
        confirm: Option<usize>,
        /// Read object ids from a file, or from stdin with `-`. A line is an id, or
        /// a row of `anyherd list` (space, id, name): rows of other spaces are skipped.
        /// Lines starting with `#` are comments.
        #[arg(long, value_name = "PATH")]
        ids_file: Option<String>,
        /// Ids of the objects to move. Their space must be the source.
        #[arg(required_unless_present = "ids_file")]
        ids: Vec<String>,
    },
}

#[derive(Debug, Subcommand)]
enum ProfileAction {
    /// Show each profile's key state. Read only.
    List,
    /// Add a profile and pair it with Anytype.
    Add {
        /// The profile's name: letters, digits, `-` and `_`. `default` is reserved.
        name: String,
        /// The Anytype server, e.g. http://127.0.0.1:31012 for the headless server.
        #[arg(long)]
        url: Option<String>,
        /// Mark the profile as the real data: switching to it in the app asks for its name.
        #[arg(long)]
        prod: bool,
        /// Only write the table. Do not pair.
        #[arg(long)]
        no_pair: bool,
    },
    /// Make a profile the one used without `--profile`.
    Default {
        /// The profile's name.
        name: String,
    },
    /// Mark an existing profile as prod, or unmark it with `--off`. Switching to a prod
    /// profile in the app asks for its name first.
    Prod {
        /// The profile's name. `default` is refused: edit `[backend]` in the file.
        name: String,
        /// Unmark the profile instead.
        #[arg(long)]
        off: bool,
    },
    /// Remove a profile. Its key is kept unless `--delete-key` is given. The default
    /// cannot be removed.
    Remove {
        /// The profile's name.
        name: String,
        /// Also delete the profile's key file. This cannot be undone.
        #[arg(long)]
        delete_key: bool,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let path = config_path(cli.config.clone());
    if cli.config.is_none() {
        if let Some(path) = path.as_deref() {
            create_first_config(path)?;
        }
    }
    let (config, warnings) = load_config(path.as_deref())?;
    // The app shows them itself: its screen would cover a line printed here.
    if cli.command.is_some() {
        for warning in &warnings {
            eprintln!("warning: {warning}");
        }
    }
    match cli.command {
        // The profile commands do not need a selected profile, so an unknown
        // `--profile` does not stop them.
        Some(Command::Profile { action }) => {
            profile_command(path.as_deref(), &config, action).await
        }
        command => run(command, &config, cli.profile.as_deref(), warnings).await,
    }
}

async fn profile_command(
    path: Option<&Path>,
    config: &Config,
    action: ProfileAction,
) -> Result<()> {
    match action {
        ProfileAction::List => {
            let rows = profiles::rows(config)?;
            println!("{}", profiles::format_list(&rows));
            Ok(())
        }
        ProfileAction::Add {
            name,
            url,
            prod,
            no_pair,
        } => {
            let new = profile_edit::NewProfile {
                name,
                url: url.unwrap_or_else(|| config.backend.url.clone()),
                prod,
            };
            profiles::add(config_file(path)?, &new, !no_pair).await
        }
        ProfileAction::Default { name } => profiles::set_default(config_file(path)?, &name),
        ProfileAction::Prod { name, off } => profiles::set_prod(config_file(path)?, &name, !off),
        ProfileAction::Remove { name, delete_key } => {
            profiles::remove(config_file(path)?, &name, delete_key)
        }
    }
}

/// The file the profile commands write. It is unknown only when there is no home folder
/// and no `--config`.
fn config_file(path: Option<&Path>) -> Result<&Path> {
    path.context("cannot find a home folder for config.toml. Pass --config <FILE>")
}

/// `warnings` are for the app. A command has printed them already.
async fn run(
    command: Option<Command>,
    config: &Config,
    profile: Option<&str>,
    warnings: Vec<String>,
) -> Result<()> {
    let selected = config::select(config, profile)?;
    match command {
        Some(Command::Profile { .. }) => Ok(()),
        Some(Command::Auth) => {
            setup::pair_and_save(&selected).await?;
            Ok(())
        }
        Some(Command::List { filter }) => {
            let backend = backend_for(&selected).await?;
            for row in list::run(&backend, &filter).await? {
                println!("{}", list::format_row(&row));
            }
            Ok(())
        }
        Some(Command::Move {
            from,
            to,
            dry_run,
            show_ids,
            permanent,
            confirm,
            ids_file,
            ids,
        }) => {
            let backend = backend_for(&selected).await?;
            let file = match &ids_file {
                Some(path) => Some(move_cmd::read_ids_file(path)?),
                None => None,
            };
            if dry_run {
                let report =
                    move_cmd::run(&backend, &from, &to, &ids, file.as_deref(), true).await?;
                println!("{}", move_cmd::format(&report, show_ids));
            } else {
                let text = move_cmd::execute(
                    &backend,
                    &from,
                    &to,
                    &ids,
                    file.as_deref(),
                    permanent,
                    confirm,
                )
                .await?;
                println!("{text}");
            }
            Ok(())
        }
        None => run_app(config, &selected, warnings).await,
    }
}

/// Opens every profile and runs the TUI on the selected one. The command line opens the
/// profiles; the TUI gets its own type for them.
async fn run_app(config: &Config, selected: &Selected, warnings: Vec<String>) -> Result<()> {
    let opened = profiles::open_all(config, selected).await?;
    let active = opened
        .iter()
        .position(|profile| profile.name == selected.name)
        .unwrap_or(0);
    let profiles = opened
        .into_iter()
        .map(|profile| anyherd_tui::ProfileBackend {
            name: profile.name,
            prod: profile.prod,
            permission: profile.permission,
            backend: profile.backend,
        })
        .collect();
    anyherd_tui::run(profiles, active, warnings).await?;
    Ok(())
}

/// The backend of `selected`, with its key. The key may pair first, as before.
async fn backend_for(selected: &Selected) -> Result<HttpBackend> {
    let key = setup::load_key(selected).await?;
    profiles::open(selected, &key)
}

/// Writes the first config file at the default location, if there is none. A file that
/// cannot be written stops anyherd: `url` and `prod` have no default to run on.
fn create_first_config(path: &Path) -> Result<()> {
    match config::create_if_missing(path) {
        Ok(true) => eprintln!("Created the config file {}.", path.display()),
        Ok(false) => {}
        Err(error) => anyhow::bail!("cannot create the config file {}: {error}", path.display()),
    }
    Ok(())
}

/// The config file to read and write: `--config`, else the default location.
fn config_path(explicit: Option<PathBuf>) -> Option<PathBuf> {
    let home = directories::BaseDirs::new().map(|dirs| dirs.home_dir().to_path_buf());
    let xdg = std::env::var("XDG_CONFIG_HOME").ok();
    explicit.or_else(|| config::default_path(xdg.as_deref(), home.as_deref()))
}

/// Reads and checks the config file, which must exist. Returns the config and the text of
/// each warning. A missing `url` or `prod` is an error that names the file, and then the
/// value.
fn load_config(path: Option<&Path>) -> Result<(Config, Vec<String>)> {
    let Some(path) = path else {
        anyhow::bail!("cannot find a home folder for config.toml. Pass --config <FILE>")
    };
    if !path.exists() {
        anyhow::bail!("config file {} does not exist", path.display());
    }
    let text = std::fs::read_to_string(path)
        .map_err(|error| anyhow::anyhow!("cannot read {}: {error}", path.display()))?;
    let text = migrate_config(path, &text)
        .with_context(|| format!("in the config file {}", path.display()))?;
    let loaded =
        config::load(&text).with_context(|| format!("in the config file {}", path.display()))?;
    config::validate(&loaded.config)?;
    Ok((loaded.config, config::log_warnings(&loaded.warnings, path)))
}

/// Moves a file in an older version to the current one, if the user approves. Without a
/// terminal nobody can answer, so the answer is no. Returns the text to load.
fn migrate_config(path: &Path, text: &str) -> Result<String> {
    let (stdin, stderr) = (std::io::stdin(), std::io::stderr());
    migrate::run(
        path,
        text,
        migrate::STEPS,
        config::CONFIG_VERSION.0,
        |new| config::validate(&config::parse(new)?),
        |planned| {
            if !(stdin.is_terminal() && stderr.is_terminal()) {
                return Ok(false);
            }
            migrate::ask(planned, path, stdin.lock(), stderr.lock())
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile_of(args: &[&str]) -> Option<String> {
        Cli::try_parse_from(args)
            .unwrap_or_else(|error| panic!("{args:?} does not parse: {error}"))
            .profile
    }

    #[test]
    fn short_p_selects_the_same_profile_as_the_long_flag() {
        for flag in ["--profile", "-p"] {
            let expected = Some("test".to_owned());
            assert_eq!(profile_of(&["anyherd", flag, "test"]), expected);
            assert_eq!(profile_of(&["anyherd", flag, "test", "list"]), expected);
            assert_eq!(profile_of(&["anyherd", "list", flag, "test"]), expected);
        }
    }

    #[test]
    fn short_p_on_move_is_the_profile_and_never_permanent() {
        let cli = Cli::try_parse_from([
            "anyherd", "move", "-p", "test", "--from", "a", "--to", "b", "id1",
        ])
        .expect("move -p parses");
        assert_eq!(cli.profile.as_deref(), Some("test"));
        let Some(Command::Move { permanent, ids, .. }) = cli.command else {
            panic!("not a move: {:?}", cli.command);
        };
        assert!(!permanent);
        assert_eq!(ids, ["id1"]);
    }
}
