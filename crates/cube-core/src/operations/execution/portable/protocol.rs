//! Typed named ports over bounded offline protocol algorithms.
use super::{bytes, field};
use crate::{
    errors::{ErrorCode, OperationError},
    operations::execution::byte_value,
    protocol::{address, fields, framing, gsm, identifier, mime, ppp, profiles, sms, time},
};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};

pub(super) fn supports(operation: &str) -> bool {
    profiles::OPERATIONS
        .iter()
        .any(|entry| entry.id == operation)
}

fn options<T: DeserializeOwned>(parameters: Value) -> Result<T, OperationError> {
    serde_json::from_value(parameters).map_err(|_| {
        OperationError::new(
            ErrorCode::InvalidParameter,
            "parameters do not match the protocol profile",
        )
    })
}

fn batch<T: DeserializeOwned, R: Serialize>(
    inputs: &Value,
    max_bytes: usize,
    mut transform: impl FnMut(T) -> Result<R, OperationError>,
) -> Result<Vec<Value>, OperationError> {
    let exceeded = || {
        OperationError::new(
            ErrorCode::ResourceLimit,
            "protocol batch output exceeds its byte budget",
        )
    };
    let mut remaining = max_bytes.min(4 << 20).checked_sub(2).ok_or_else(exceeded)?;
    let mut output = Vec::new();
    for item in field::<profiles::Batch<T>>(inputs, "items")?.0 {
        let value = crate::operations::contracts::canonical_value(
            serde_json::to_value(transform(item)?).map_err(|_| exceeded())?,
        );
        let bytes = serde_json::to_vec(&value).map_err(|_| exceeded())?.len();
        let separator = usize::from(!output.is_empty());
        remaining = remaining
            .checked_sub(bytes + separator)
            .ok_or_else(exceeded)?;
        output.push(value);
    }
    Ok(output)
}

fn invalid_selection() -> OperationError {
    OperationError::new(
        ErrorCode::InvalidInput,
        "select one SMS byte record or an explicit batch",
    )
}

fn sms_decode(inputs: &Value, settings: sms::Options) -> Result<Value, OperationError> {
    let sources = match (inputs.get("input"), inputs.get("pdus")) {
        (Some(pdu), None) => vec![bytes(pdu)?],
        (None, Some(pdus)) => pdus
            .as_array()
            .ok_or_else(invalid_selection)?
            .iter()
            .map(bytes)
            .collect::<Result<Vec<_>, _>>()?,
        _ => return Err(invalid_selection()),
    };
    let reports = sms::decode_batch(sources.iter().map(Vec::as_slice), settings)?;
    Ok(json!({ "reports": reports }))
}

fn sms_encode(inputs: &Value, settings: sms::Options) -> Result<Value, OperationError> {
    let messages = field::<sms::MessageBatch>(inputs, "messages")?.0;
    let pdus = profiles::Pdus(
        messages
            .iter()
            .map(|message| {
                sms::encode(message, settings)
                    .map(|data| crate::operations::contracts::values::Bytes { data })
            })
            .collect::<Result<Vec<_>, _>>()?,
    );
    let first = (pdus.0.len() == 1).then(|| byte_value(pdus.0[0].data.clone()));
    let mut result = json!({"pdus": pdus});
    if let Some(first) = first {
        result["output"] = first;
    }
    Ok(result)
}

pub(super) fn execute(
    id: &str,
    inputs: Value,
    settings: Value,
    budget: super::super::Budget,
    _: Option<super::super::Elapsed<'_>>,
) -> Result<Value, OperationError> {
    let raw = || bytes(&inputs["input"]);
    let text = || field::<String>(&inputs, "input");
    let output = |data| json!({"output": byte_value(data)});
    Ok(match id {
        "encoding.mime_base64.encode" => output(mime::base64_encode(&raw()?)?),
        "encoding.mime_base64.decode" => output(mime::base64_decode(&raw()?)?),
        "encoding.quoted_printable.encode" | "encoding.quoted_printable.decode" => {
            let settings: mime::Options = options(settings)?;
            let data = raw()?;
            let converted = if id.ends_with(".encode") {
                mime::quoted_encode(&data, settings.mode)?
            } else {
                mime::quoted_decode(&data, settings.mode)?
            };
            output(converted)
        }
        "binary.slip.encode" | "binary.slip.decode" => {
            let settings: framing::SlipOptions = options(settings)?;
            let data = raw()?;
            if id.ends_with(".encode") {
                output(framing::slip_encode(
                    &data,
                    settings.leading_end,
                    settings.trailing_end,
                )?)
            } else {
                let (out, consumed) =
                    framing::slip_decode(&data, settings.leading_end, settings.trailing_end)?;
                json!({"output":byte_value(out),"consumed":consumed})
            }
        }
        "binary.cobs.encode" | "binary.cobs.decode" => {
            let settings: framing::CobsOptions = options(settings)?;
            let data = raw()?;
            let converted = if id.ends_with(".encode") {
                framing::cobs_encode(&data, settings.delimited)?
            } else {
                framing::cobs_decode(&data, settings.delimited)?
            };
            output(converted)
        }
        "binary.ppp.encode" => {
            let settings: ppp::EncodeOptions = options(settings)?;
            let (data, valid_bits) = ppp::encode(&raw()?, settings.protocol, settings.framing)?;
            json!({"output":byte_value(data),"valid_bits":valid_bits})
        }
        "binary.ppp.decode" => {
            let count = inputs
                .get("valid_bits")
                .map(|_| field::<u32>(&inputs, "valid_bits"))
                .transpose()?;
            json!({"frames":ppp::decode(&raw()?, count.map(|x|x as usize), options(settings)?)?})
        }
        "encoding.punycode.encode" | "encoding.punycode.decode" => {
            let settings: address::PunycodeOptions = options(settings)?;
            let input = text()?;
            let converted = if id.ends_with(".encode") {
                address::punycode_encode(&input, settings.prefix)?
            } else {
                address::punycode_decode(&input, settings.prefix)?
            };
            json!({"output":converted})
        }
        "web.uri.parse" => {
            let settings: address::Options = options(settings)?;
            let base = inputs.get("base").and_then(Value::as_str);
            json!({"report":address::parse(&text()?, base, settings.profile)?})
        }
        "web.http_fields.parse" => {
            let settings: fields::Options = options(settings)?;
            json!({"report":fields::parse(&raw()?, settings.allow_obs_fold)?})
        }
        "text.timestamp.parse" => {
            json!({"reports":batch(&inputs, budget.output_bytes, |s: String| time::parse_rfc3339(&s))?})
        }
        "text.timestamp.from_unix" => {
            let settings: time::UnitOptions = options(settings)?;
            json!({"reports":batch(&inputs, budget.output_bytes, |n| time::from_unix(n, settings.unit))?})
        }
        "text.timestamp.to_unix" => {
            let settings: time::UnitOptions = options(settings)?;
            json!({"values":batch(&inputs, budget.output_bytes, |s: String| time::to_unix(&time::parse_rfc3339(&s)?, settings.unit))?})
        }
        "text.uuid.parse" => {
            json!({"reports":batch(&inputs, budget.output_bytes, |s: String| identifier::parse_uuid(&s))?})
        }
        "text.uuid.format" => {
            json!({"reports":batch(&inputs, budget.output_bytes, |bytes| Ok(identifier::format_uuid(bytes)))?})
        }
        "text.ulid.parse" => {
            json!({"reports":batch(&inputs, budget.output_bytes, |s: String| identifier::parse_ulid(&s))?})
        }
        "text.ulid.format" => {
            json!({"reports":batch(&inputs, budget.output_bytes, |bytes| Ok(identifier::format_ulid(bytes)))?})
        }
        "encoding.gsm7.encode" => output(gsm::encode(&text()?)?),
        "encoding.gsm7.decode" => json!({"output":gsm::decode(&raw()?)?}),
        "encoding.gsm7.pack" | "encoding.gsm7.unpack" => {
            let settings: gsm::Packing = options(settings)?;
            let data = raw()?;
            let converted = if id.ends_with(".pack") {
                gsm::pack(&data, settings.count, settings.fill_bits)?
            } else {
                gsm::unpack(&data, settings.count, settings.fill_bits)?
            };
            output(converted)
        }
        "binary.sms.decode" => sms_decode(&inputs, options(settings)?)?,
        "binary.sms.encode" => sms_encode(&inputs, options(settings)?)?,
        _ => unreachable!("the module-owned protocol operation was checked"),
    })
}
