#![forbid(unsafe_code)]

use std::process::ExitCode;

use clap::Parser;
use mirrorctl::cli::{Cli, run};
use mirrorctl::logger;

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            logger::error(&error.to_string());
            ExitCode::FAILURE
        }
    }
}
