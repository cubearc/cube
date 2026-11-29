//! Shared document input at the CLI boundary for typed profiles.
use cube_core::{
    errors::{ErrorCode, OperationError},
    operations::execution::{self, Budget},
};
use serde_json::Value;
use std::{error::Error, io::Write, path::PathBuf};

pub(crate) fn invoke(
    input: crate::Input,
    id: &'static str,
    limit: usize,
) -> Result<(Value, Budget), Box<dyn Error>> {
    let raw = input.read_bounded(limit, id)?;
    let request = cube_core::pipeline::json::parse_with_limits(
        std::str::from_utf8(&raw)?,
        limit,
        20,
        2_500_000,
    )
    .map_err(|failure| (*failure.error).operation(id))?;
    let valid = request.as_object().is_some_and(|fields| {
        fields.len() == 2 && fields.contains_key("inputs") && fields.contains_key("parameters")
    });
    if !valid {
        return Err(OperationError::new(
            ErrorCode::InvalidInput,
            "request needs exactly inputs and parameters",
        )
        .operation(id)
        .into());
    }
    let budget = Budget {
        input_bytes: limit,
        output_bytes: limit,
        ..Budget::default()
    };
    Ok((
        execution::invoke(id, 1, &request["inputs"], &request["parameters"], budget)?,
        budget,
    ))
}

#[derive(clap::Args)]
pub(crate) struct OutputArgs {
    #[command(flatten)]
    input: crate::Input,
    /// Write the named result to a new file
    #[arg(long)]
    output: Option<PathBuf>,
    /// Export a named byte port as raw bytes
    #[arg(long, requires = "output")]
    output_port: Option<String>,
}

pub(crate) fn run_output(
    args: OutputArgs,
    operation: &'static str,
    limit: usize,
    output: &mut impl Write,
) -> Result<(), Box<dyn Error>> {
    let (result, _) = invoke(args.input, operation, limit)?;
    if let Some(path) = args.output {
        let data = if let Some(port) = args.output_port {
            let source = result
                .get(port)
                .and_then(|value| value["base64"].as_str())
                .ok_or("named byte result is unavailable")?;
            cube_core::encoding::base64_decode(source)?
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
