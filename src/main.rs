//! **Folder** is a CLI tool that allows you create and delete folders in your filesystem. It's cross-platform.
//!
//! Creating a folder looks like this:
//!
//! ```sh
//! folder new dirname
//! ```
//!
//! that'll create the path `dirname/`.
//!
//! Deleting folders looks like this:
//!
//! ```sh
//! folder del dirname
//! ```
//!
//! that'll delete the path `dirname/`.

use folder::FolderConfig;
use std::env;
use std::process;
use std::process::ExitCode;

use crate::folder::Mode;

mod cli;
mod folder;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();

    // Evaluate cli options first because some of them could exit right away.
    cli::parse_options(&args);
    let config = parse_config(&args);

    match folder::run(&config) {
        Ok(_) => ExitCode::from(0),
        Err(err) => {
            eprintln!("{err}");
            ExitCode::from(1)
        }
    }
}

pub fn parse_config<'a>(args: &'a [String]) -> FolderConfig<'a> {
    if args.len() < 2 {
        eprintln!("folder: More arguments needed");
        process::exit(1);
    }

    let mode = Mode::resolve_mode(&args[0]);

    let dir_name = &args[1];

    FolderConfig { mode, dir_name }
}
