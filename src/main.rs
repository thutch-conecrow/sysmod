mod actor;
mod catalog;
mod cli;
mod connection;
mod paths;
mod protocol;
mod resource;
mod zone;

use std::path::PathBuf;

use clap::Parser;
use cli::{Cli, Command, EntityCommand};

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    let catalog_path = cli
        .catalog
        .map_or_else(paths::catalog_path, PathBuf::from);

    match cli.command {
        Command::Init => catalog::commands::init(&catalog_path)?,
        Command::Validate => catalog::commands::validate(&catalog_path)?,

        Command::Zone(cmd) => match cmd {
            EntityCommand::Add(ref args) => zone::commands::add(args, &catalog_path)?,
            EntityCommand::Edit(ref args) => zone::commands::edit(args, &catalog_path)?,
            EntityCommand::Remove(ref args) => zone::commands::remove(&args.id, &catalog_path)?,
            EntityCommand::List(ref args) => zone::commands::list(args, &catalog_path)?,
        },

        Command::Resource(cmd) => match cmd {
            EntityCommand::Add(ref args) => resource::commands::add(args, &catalog_path)?,
            EntityCommand::Edit(ref args) => resource::commands::edit(args, &catalog_path)?,
            EntityCommand::Remove(ref args) => {
                resource::commands::remove(&args.id, &catalog_path)?;
            }
            EntityCommand::List(ref args) => resource::commands::list(args, &catalog_path)?,
        },

        Command::Actor(cmd) => match cmd {
            EntityCommand::Add(ref args) => actor::commands::add(args, &catalog_path)?,
            EntityCommand::Edit(ref args) => actor::commands::edit(args, &catalog_path)?,
            EntityCommand::Remove(ref args) => {
                actor::commands::remove(&args.id, &catalog_path)?;
            }
            EntityCommand::List(ref args) => actor::commands::list(args, &catalog_path)?,
        },

        Command::Connection(cmd) => match cmd {
            EntityCommand::Add(ref args) => connection::commands::add(args, &catalog_path)?,
            EntityCommand::Edit(ref args) => connection::commands::edit(args, &catalog_path)?,
            EntityCommand::Remove(ref args) => {
                connection::commands::remove(&args.id, &catalog_path)?;
            }
            EntityCommand::List(ref args) => connection::commands::list(args, &catalog_path)?,
        },

        Command::Protocol(cmd) => match cmd {
            EntityCommand::Add(ref args) => protocol::commands::add(args, &catalog_path)?,
            EntityCommand::Edit(ref args) => protocol::commands::edit(args, &catalog_path)?,
            EntityCommand::Remove(ref args) => {
                protocol::commands::remove(&args.id, &catalog_path)?;
            }
            EntityCommand::List(ref args) => protocol::commands::list(args, &catalog_path)?,
        },
    }

    Ok(())
}
