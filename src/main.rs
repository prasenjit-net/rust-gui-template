mod app;
mod bootstrap;
mod check;
mod cli;
mod platform;
mod settings;
mod storage;
mod ui;

use clap::Parser;
use std::process::ExitCode;

/// The name people see; the package has it in lowercase.
pub(crate) const APP_NAME: &str = "Starter";

fn main() -> ExitCode {
    let cli = cli::Cli::parse();
    match cli.command {
        Some(cli::Command::Check(args)) => return check::run(&args),
        Some(cli::Command::Licenses) => {
            for text in [
                include_str!("../LICENSE"),
                include_str!("../assets/fonts/InstrumentSans-OFL.txt"),
                include_str!("../assets/fonts/JetBrainsMono-OFL.txt"),
            ] {
                println!("{text}");
            }
            return ExitCode::SUCCESS;
        }
        None => {}
    }
    match bootstrap::run(cli.window) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{}: {error}", env!("CARGO_PKG_NAME"));
            #[cfg(target_os = "windows")]
            platform::show_failure(&error.to_string());
            ExitCode::from(2)
        }
    }
}
