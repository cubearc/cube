//! Document and byte-output transport for historical profiles.
use cube_core::legacy::profiles;
use std::{error::Error, io::Write};

#[derive(clap::Subcommand)]
pub(crate) enum Command {
    /// Run one explicit historical encoding or file profile
    Profile(Args),
}

#[derive(clap::Args)]
pub(crate) struct Args {
    #[arg(value_parser = clap::builder::PossibleValuesParser::new(
        profiles::OPERATIONS.iter().filter_map(|item| item.command.strip_prefix("legacy profile "))
    ))]
    profile: String,
    #[command(flatten)]
    invocation: crate::profilecmd::OutputArgs,
}

pub(crate) fn run(command: Command, output: &mut impl Write) -> Result<(), Box<dyn Error>> {
    let Command::Profile(args) = command;
    let id = profiles::OPERATIONS
        .iter()
        .find(|item| item.command.strip_prefix("legacy profile ") == Some(args.profile.as_str()))
        .ok_or("unknown legacy profile")?
        .id;
    crate::profilecmd::run_output(args.invocation, id, profiles::MAX_DOCUMENT, output)
}
