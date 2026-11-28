//! CLI binding for the versioned offline signal profiles.
use cube_core::media::signal::profiles;
use std::{error::Error, io::Write, path::PathBuf};

#[derive(clap::Args)]
pub(crate) struct Args {
    #[arg(value_parser = clap::builder::PossibleValuesParser::new(
        profiles::OPERATIONS.iter().filter_map(|item| item.command.strip_prefix("audio profile "))
    ))]
    profile: String,
    #[command(flatten)]
    input: crate::Input,
    /// Write the named JSON result to a new file instead of standard output
    #[arg(long)]
    output: Option<PathBuf>,
    /// Export a named byte result as raw bytes or the SSTV image as PNG
    #[arg(long, requires = "output")]
    output_port: Option<String>,
}

pub(super) fn run(args: Args, output: &mut impl Write) -> Result<(), Box<dyn Error>> {
    let id = profiles::command(&args.profile).ok_or("unknown signal profile")?;
    let (result, _) = crate::profilecmd::invoke(args.input, id, profiles::MAX_DOCUMENT)?;
    if let Some(path) = args.output {
        let bytes = if let Some(port) = args.output_port {
            let value = result.get(port.as_str()).ok_or("named result was absent")?;
            if port == "image" {
                cube_core::operations::execution::decode_image_samples(value)?.encode_png()?
            } else {
                let encoded = value
                    .get("base64")
                    .and_then(serde_json::Value::as_str)
                    .ok_or("named result is not a byte port")?;
                cube_core::encoding::base64_decode(encoded)?
            }
        } else {
            let mut document = serde_json::to_vec(&result)?;
            document.push(b'\n');
            document
        };
        crate::pipelinecmd::write_new(&path, &bytes)?;
    } else {
        serde_json::to_writer(&mut *output, &result)?;
        writeln!(output)?;
    }
    Ok(())
}
