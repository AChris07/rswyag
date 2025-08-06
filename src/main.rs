mod argparser;
mod dao;

use anyhow::Result;
use argparser::{Cli, Commands};
use clap::Parser;

use std::path::PathBuf;

fn main() -> Result<()> {
    let args = Cli::parse();

    match args.command {
        Commands::Add { path } => {
            println!("Adding {path:?}");
        }
        Commands::Init { path } => {
            let actual_path = path.unwrap_or(PathBuf::from("."));
            dao::gitrepository::repository_create(actual_path)?;
        }
    }

    Ok(())
}
