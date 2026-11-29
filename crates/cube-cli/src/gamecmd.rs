//! CLI adapter for the module-owned game catalog.
use crate::profilecmd::{self, OutputArgs};
use cube_core::games::profiles;
use std::{error::Error, io::Write};

const PREFIX: &str = "game profile ";

#[derive(clap::Subcommand)]
pub(crate) enum Command {
    /// Run one bounded game profile
    Profile(Args),
}

#[derive(clap::Args)]
pub(crate) struct Args {
    #[arg(value_parser = clap::builder::PossibleValuesParser::new(
        profiles::OPERATIONS.iter().filter_map(|entry| entry.command.strip_prefix(PREFIX))
    ))]
    profile: String,
    #[command(flatten)]
    invocation: OutputArgs,
}

pub(crate) fn run(command: Command, output: &mut impl Write) -> Result<(), Box<dyn Error>> {
    let Command::Profile(args) = command;
    let operation = profiles::OPERATIONS
        .iter()
        .find(|entry| entry.command.strip_prefix(PREFIX) == Some(args.profile.as_str()))
        .ok_or("unknown game profile")?;
    profilecmd::run_output(
        args.invocation,
        operation.id,
        profiles::MAX_DOCUMENT,
        output,
    )
}
