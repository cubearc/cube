//! CLI adapter for the module-owned protocol catalog.
use crate::profilecmd::{self, OutputArgs};
use cube_core::protocol::profiles;
use std::{error::Error, io::Write};

const PREFIX: &str = "protocol profile ";

#[derive(clap::Subcommand)]
pub(crate) enum Command {
    /// Run one bounded offline protocol profile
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
        .ok_or("unknown offline protocol profile")?;
    profilecmd::run_output(
        args.invocation,
        operation.id,
        profiles::MAX_DOCUMENT,
        output,
    )
}
