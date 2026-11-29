//! Document and byte-output transport for historical profiles.
use cube_core::{encoding, legacy::profiles};
use std::{error::Error, io::Write, path::PathBuf};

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
    input: crate::Input,
    /// Write the named result to a new file
    #[arg(long)]
    output: Option<PathBuf>,
    /// Export a named byte port as raw bytes
    #[arg(long, requires = "output")]
    output_port: Option<String>,
}

pub(crate) fn run(command: Command, output: &mut impl Write) -> Result<(), Box<dyn Error>> {
    let Command::Profile(args) = command;
    let id = profiles::OPERATIONS
        .iter()
        .find(|item| item.command.strip_prefix("legacy profile ") == Some(args.profile.as_str()))
        .ok_or("unknown legacy profile")?
        .id;
    let (result, _) = crate::profilecmd::invoke(args.input, id, profiles::MAX_DOCUMENT)?;
    if let Some(path) = args.output {
        let data = if let Some(port) = args.output_port {
            let source = result
                .get(port)
                .and_then(|value| value["base64"].as_str())
                .ok_or("named byte result is unavailable")?;
            encoding::base64_decode(source)?
        } else {
            let mut data = serde_json::to_vec(&result)?;
            data.push(b'\n');
            data
        };
        crate::pipelinecmd::write_new(&path, &data)?;
    } else {
        serde_json::to_writer(&mut *output, &result)?;
        writeln!(output)?;
    }
    Ok(())
}
