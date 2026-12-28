//! Command-line arguments. Without a command, the desktop app opens.
use crate::settings::ThemeChoice;
use clap::{Args, Parser, Subcommand, ValueEnum};
use std::path::PathBuf;

/// A desktop app built with Rust and egui
///
/// Without a command, opens the desktop app.
#[derive(Debug, Parser)]
#[command(version, args_conflicts_with_subcommands = true)]
pub(crate) struct Cli {
    #[command(flatten)]
    pub(crate) window: WindowArgs,
    #[command(subcommand)]
    pub(crate) command: Option<Command>,
}

/// How the desktop app starts.
#[derive(Debug, Default, Args)]
pub(crate) struct WindowArgs {
    /// Checklist or text file to open in the desktop app
    pub(crate) file: Option<PathBuf>,
    /// Theme to start with, instead of the one in the settings
    #[arg(long, value_enum)]
    pub(crate) theme: Option<ThemeChoice>,
    /// Neither read nor write settings and the last session
    #[arg(long)]
    pub(crate) fresh: bool,
}

#[derive(Debug, Subcommand)]
pub(crate) enum Command {
    /// Report how much of a checklist is done
    ///
    /// Exits with 0, with 1 if --fail-if-open is given and something is open,
    /// and with 2 if the file cannot be read.
    Check(CheckArgs),
    /// Show the licenses of the app and its fonts
    Licenses,
}

#[derive(Debug, Args)]
pub(crate) struct CheckArgs {
    /// Checklist file
    pub(crate) file: PathBuf,
    /// Leave out what is done
    #[arg(short, long)]
    pub(crate) open_only: bool,
    /// Fail if something is still open, for use in scripts and CI
    #[arg(long)]
    pub(crate) fail_if_open: bool,
    /// How to report
    #[arg(short, long, value_enum, default_value = "text")]
    pub(crate) format: Format,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub(crate) enum Format {
    Text,
    Json,
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    #[test]
    fn arguments_are_consistent() {
        Cli::command().debug_assert();
    }

    #[test]
    fn a_file_opens_the_app_and_a_command_does_not() {
        let cli = Cli::parse_from(["app", "list.json", "--theme", "high-contrast"]);
        assert_eq!(cli.window.file, Some("list.json".into()));
        assert_eq!(cli.window.theme, Some(ThemeChoice::HighContrast));
        assert!(cli.command.is_none());
        let cli = Cli::parse_from(["app", "check", "list.json", "--open-only"]);
        let Some(Command::Check(args)) = cli.command else {
            panic!("no command");
        };
        assert!(args.open_only && !args.fail_if_open);
    }
}
