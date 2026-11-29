//! Adapt literal/file/stdin input and exclusive output to typed conversion.
use clap::Args;
use cube_core::{
    encoding::conversion::{self, Format, Preset, SourceOptions, TargetOptions, profiles},
    text::transcode::{self, Charset, LossPolicy, SourceBom, TargetBom},
};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use std::{error::Error, io::Write, path::PathBuf};

fn named<T: DeserializeOwned>(value: &str) -> Result<T, String> {
    serde_json::from_value(Value::String(value.to_owned())).map_err(|e| e.to_string())
}

fn options<T: DeserializeOwned>(value: &str) -> Result<T, String> {
    serde_json::from_str(value).map_err(|e| e.to_string())
}

#[derive(Args)]
struct Output {
    /// Write output to a new file instead of stdout
    #[arg(long)]
    output: Option<PathBuf>,
    /// Include typed output and metadata as JSON
    #[arg(long)]
    json: bool,
}

impl Output {
    fn write(
        self,
        raw: bool,
        data: &[u8],
        report: impl Serialize,
        stdout: &mut impl Write,
    ) -> Result<(), Box<dyn Error>> {
        let bytes = if self.json {
            let value = if raw {
                json!({"base64": cube_core::encoding::base64_encode(data)})
            } else {
                Value::String(std::str::from_utf8(data)?.to_owned())
            };
            let mut json = serde_json::to_vec(&json!({"output":value,"report":report}))?;
            json.push(b'\n');
            json
        } else if raw {
            if let Some(path) = self.output {
                return crate::pipelinecmd::write_new(&path, data);
            }
            return Ok(stdout.write_all(data)?);
        } else {
            let mut text = data.to_vec();
            text.push(b'\n');
            text
        };
        if let Some(path) = self.output {
            crate::pipelinecmd::write_new(&path, &bytes)
        } else {
            Ok(stdout.write_all(&bytes)?)
        }
    }
}

#[derive(Args)]
pub(crate) struct Convert {
    /// Exact source format
    #[arg(long, value_parser = named::<Format>)]
    from: Format,
    /// Exact target format
    #[arg(long, value_parser = named::<Format>)]
    to: Format,
    /// Input preset (strict or relaxed)
    #[arg(long, default_value = "strict", value_parser = named::<Preset>)]
    policy: Preset,
    /// JSON object with explicit source overrides
    #[arg(long, default_value = "{}", value_parser = options::<SourceOptions>)]
    source_options: SourceOptions,
    /// JSON object with explicit target overrides
    #[arg(long, default_value = "{}", value_parser = options::<TargetOptions>)]
    target_options: TargetOptions,
    /// Optional lower work ceiling
    #[arg(long)]
    max_work: Option<u64>,
    #[command(flatten)]
    input: crate::Input,
    #[command(flatten)]
    output: Output,
}

pub(crate) fn convert(args: Convert, stdout: &mut impl Write) -> Result<(), Box<dyn Error>> {
    let from_raw = args.from.is_raw();
    let to_raw = args.to.is_raw();
    let operation = profiles::id(from_raw, to_raw);
    let options = conversion::Options {
        from: args.from,
        to: args.to,
        preset: args.policy,
        source: args.source_options,
        target: args.target_options,
        max_work: args.max_work,
    };
    let result = if from_raw {
        let input = args.input.read_bounded(conversion::MAX_BYTES, operation)?;
        conversion::convert(conversion::Input::Bytes(&input), options)
    } else {
        let input = args
            .input
            .read_text_limit(conversion::MAX_BYTES, operation)?;
        conversion::convert(conversion::Input::Text(&input), options)
    }
    .map_err(|e| e.operation(operation))?;
    args.output
        .write(to_raw, result.output.as_bytes(), result.report, stdout)
}

#[derive(Args)]
pub(crate) struct Transcode {
    /// Explicit source charset
    #[arg(long, value_parser = named::<Charset>)]
    from: Charset,
    /// Explicit target charset
    #[arg(long, value_parser = named::<Charset>)]
    to: Charset,
    /// Source marker policy (preserve, strip, require, or forbid)
    #[arg(long, value_parser = named::<SourceBom>)]
    source_bom: Option<SourceBom>,
    /// Target marker policy (omit or emit)
    #[arg(long, value_parser = named::<TargetBom>)]
    target_bom: Option<TargetBom>,
    /// Malformed-source policy (strict, replace, or ignore)
    #[arg(long, default_value = "strict", value_parser = named::<LossPolicy>)]
    decode_errors: LossPolicy,
    /// Unrepresentable-target policy (strict, replace, or ignore)
    #[arg(long, default_value = "strict", value_parser = named::<LossPolicy>)]
    encode_errors: LossPolicy,
    #[command(flatten)]
    input: crate::Input,
    #[command(flatten)]
    output: Output,
}

pub(crate) fn transcode(args: Transcode, stdout: &mut impl Write) -> Result<(), Box<dyn Error>> {
    let input = args
        .input
        .read_bounded(transcode::MAX_INPUT, profiles::TRANSCODE)?;
    let result = transcode::transcode(
        &input,
        transcode::Options {
            from: args.from,
            to: args.to,
            source_bom: args.source_bom,
            target_bom: args.target_bom,
            decode_errors: args.decode_errors,
            encode_errors: args.encode_errors,
        },
    )
    .map_err(|e| e.operation(profiles::TRANSCODE))?;
    args.output
        .write(true, &result.output, result.report, stdout)
}
