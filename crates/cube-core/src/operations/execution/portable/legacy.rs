//! Named byte and text profiles for historical formats.
use super::{bytes, field};
use crate::{
    encoding::{code_page, ita2},
    errors::{ErrorCode, OperationError},
    legacy::{
        apple_dos, atari_basic, d64, disk_geometry, dos, escp, fat, instruction, keyboard,
        linked_basic, load, profiles, punch_card, retro_text, tos,
    },
    operations::execution::byte_value,
};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

pub(super) fn supports(operation: &str) -> bool {
    profiles::OPERATIONS.iter().any(|spec| spec.id == operation)
}

fn options<T: DeserializeOwned>(parameters: Value) -> Result<T, OperationError> {
    serde_json::from_value(parameters).map_err(|_| {
        OperationError::new(
            ErrorCode::InvalidParameter,
            "parameters do not match the legacy profile",
        )
    })
}

fn with_bytes(report: impl serde::Serialize, name: &str, data: Option<&[u8]>) -> Value {
    let mut value = json!({"report": report});
    if let Some(data) = data {
        value[name] = byte_value(data.to_vec());
    }
    value
}

fn decode_tape(inputs: &Value, settings: ita2::DecodeOptions) -> Result<Value, OperationError> {
    let codes = match (inputs.get("codes"), inputs.get("data"), settings.packing) {
        (Some(_), None, None) => field::<profiles::Codes>(inputs, "codes")?.0,
        (None, Some(data), Some(packing)) => ita2::unpack_tape(&bytes(data)?, packing)?,
        _ => {
            return Err(OperationError::new(
                ErrorCode::InvalidInput,
                "select exact ITA2 codes or packed data with explicit packing",
            ));
        }
    };
    Ok(json!({"report":ita2::read_tape(&codes, settings.initial_shift)?,"codes":codes}))
}

pub(super) fn execute(
    id: &str,
    inputs: Value,
    parameters: Value,
    _: super::super::Budget,
    _: Option<super::super::Elapsed<'_>>,
) -> Result<Value, OperationError> {
    Ok(match id {
        "encoding.code_page.encode" => {
            let settings: code_page::Options = options(parameters)?;
            json!({"output":byte_value(code_page::encode(&field::<String>(&inputs,"input")?, settings.profile)?)})
        }
        "encoding.code_page.decode" => {
            let settings: code_page::Options = options(parameters)?;
            json!({"output":code_page::decode(&bytes(&inputs["input"])?, settings.profile)?})
        }
        "symbol.ita2.encode" => {
            let settings: ita2::EncodeOptions = options(parameters)?;
            let codes =
                ita2::write_tape(&field::<String>(&inputs, "text")?, settings.initial_shift)?;
            let mut output =
                json!({"report":ita2::read_tape(&codes, settings.initial_shift)?,"codes":codes});
            if let Some(bit_order) = settings.bit_order {
                let (data, valid_bits) = ita2::pack_tape(&codes, bit_order)?;
                output["packed"] = byte_value(data);
                output["valid_bits"] = json!(valid_bits);
            }
            output
        }
        "symbol.ita2.decode" => decode_tape(&inputs, options(parameters)?)?,
        "file.load_segments.inspect" => {
            let (report, payload) = load::inspect(&bytes(&inputs["input"])?, options(parameters)?)?;
            with_bytes(report, "payload", payload.as_deref())
        }
        "file.atr.inspect" => {
            let data = bytes(&inputs["input"])?;
            let (report, sector) = disk_geometry::atr(&data, options(parameters)?)?;
            with_bytes(report, "sector", sector)
        }
        "file.atari_st.inspect" => {
            let data = bytes(&inputs["input"])?;
            let (report, sector) = disk_geometry::st(&data, options(parameters)?)?;
            with_bytes(report, "sector", sector)
        }
        "file.dos_layout.inspect" => {
            let settings: dos::Options = options(parameters)?;
            json!({"report": dos::inspect(&bytes(&inputs["input"])?, settings.profile)?})
        }
        "file.tos_prg.inspect" => json!({"report": tos::inspect(&bytes(&inputs["input"])?)?}),
        "encoding.retro_text.encode" => {
            let settings: retro_text::Options = options(parameters)?;
            let output = match (inputs.get("text"), inputs.get("tokens")) {
                (Some(_), None) => {
                    retro_text::encode(&field::<String>(&inputs, "text")?, settings.profile)?
                }
                (None, Some(_)) => retro_text::encode_tokens(
                    &field::<profiles::RetroTokens>(&inputs, "tokens")?.0,
                    settings.profile,
                )?,
                _ => {
                    return Err(OperationError::new(
                        ErrorCode::InvalidInput,
                        "select historical text or exact tokens",
                    ));
                }
            };
            json!({"output":byte_value(output)})
        }
        "encoding.retro_text.decode" => {
            let settings: retro_text::Options = options(parameters)?;
            let (tokens, text) = retro_text::decode(&bytes(&inputs["input"])?, settings.profile)?;
            let mut output = json!({"tokens":tokens});
            if let Some(text) = text {
                output["text"] = json!(text);
            }
            output
        }
        "symbol.punch_card.encode" => {
            let cards = punch_card::encode(
                &field::<profiles::TextCards>(&inputs, "cards")?.0,
                options(parameters)?,
            )?;
            json!({"cards":cards, "rows":punch_card::rows()})
        }
        "symbol.punch_card.decode" => {
            let cards = punch_card::decode(
                &field::<profiles::PunchCards>(&inputs, "cards")?.0,
                options(parameters)?,
            )?;
            json!({"cards":cards, "rows":punch_card::rows()})
        }
        "file.escp.inspect" => {
            let settings: escp::Options = options(parameters)?;
            json!({"report": escp::inspect(&bytes(&inputs["input"])?, settings.profile)?})
        }
        "file.fat.inspect" => {
            let (report, file) = fat::inspect(&bytes(&inputs["input"])?, options(parameters)?)?;
            with_bytes(report, "file", file.as_deref())
        }
        "file.d64.inspect" => {
            let (report, file) = d64::inspect(&bytes(&inputs["input"])?, options(parameters)?)?;
            with_bytes(report, "file", file.as_deref())
        }
        "file.apple_dos.inspect" => {
            let (report, file) =
                apple_dos::inspect(&bytes(&inputs["input"])?, options(parameters)?)?;
            with_bytes(report, "file", file.as_deref())
        }
        "file.linked_basic.encode" => {
            let settings: linked_basic::Options = options(parameters)?;
            let output = match (inputs.get("text"), inputs.get("lines")) {
                (Some(_), None) => {
                    linked_basic::encode(&field::<String>(&inputs, "text")?, settings)?
                }
                (None, Some(_)) => linked_basic::encode_raw(
                    &field::<profiles::BasicLines>(&inputs, "lines")?.0,
                    settings,
                )?,
                _ => {
                    return Err(OperationError::new(
                        ErrorCode::InvalidInput,
                        "select source text or exact BASIC lines",
                    ));
                }
            };
            json!({"output":byte_value(output)})
        }
        "file.linked_basic.decode" => {
            json!({"report":linked_basic::decode(&bytes(&inputs["input"])?,options(parameters)?)?})
        }
        "file.atari_basic.inspect" => {
            json!({"report":atari_basic::inspect(&bytes(&inputs["input"])?,options(parameters)?)?})
        }
        "symbol.keyboard.decode" => {
            let settings: keyboard::Options = options(parameters)?;
            let report = match (settings.profile, inputs.get("data"), inputs.get("usages")) {
                (keyboard::Profile::Ps2Set2, Some(data), None) => {
                    keyboard::ps2(&bytes(data)?, settings.allow_unknown)?
                }
                (keyboard::Profile::UsbHid17, None, Some(_)) => keyboard::hid(
                    &field::<profiles::Usages>(&inputs, "usages")?.0,
                    settings.allow_unknown,
                )?,
                _ => {
                    return Err(OperationError::new(
                        ErrorCode::InvalidInput,
                        "keyboard input does not match the selected profile",
                    ));
                }
            };
            json!({"report":report})
        }
        "binary.instruction.decode" => {
            json!({"report": instruction::decode(&bytes(&inputs["input"])?,options(parameters)?)?})
        }
        _ => unreachable!("the legacy profile was checked"),
    })
}
