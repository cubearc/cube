//! PS/2 Set 2 transitions and USB HID 1.7 Keyboard/Keypad usage observations.
use super::{
    keyboard_hid::USAGES,
    layout::{bound, invalid, resource, slice},
};
use crate::{encoding, errors::OperationError};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

const PAUSE: &[u8] = &[0xe1, 0x14, 0x77, 0xe1, 0xf0, 0x14, 0xf0, 0x77];
const PRINT_MAKE: &[u8] = &[0xe0, 0x12, 0xe0, 0x7c];
const PRINT_BREAK: &[u8] = &[0xe0, 0xf0, 0x7c, 0xe0, 0xf0, 0x12];

#[derive(Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Profile {
    #[serde(rename = "ps2_set2")]
    Ps2Set2,
    #[serde(rename = "usb_hid_1_7")]
    UsbHid17,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Options {
    pub profile: Profile,
    #[serde(default)]
    pub allow_unknown: bool,
}

#[derive(Clone, Copy, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    Make,
    Break,
    Pulse,
    Unknown,
}

#[derive(Serialize, JsonSchema)]
pub struct Event {
    pub offset: u32,
    pub raw_hex: String,
    pub key: Option<&'static str>,
    pub action: Action,
}

#[derive(Serialize, JsonSchema)]
pub struct Usage {
    pub id: u16,
    pub name: Option<&'static str>,
}

#[derive(Serialize, JsonSchema)]
#[serde(tag = "profile")]
pub enum Report {
    #[serde(rename = "ps2_set2")]
    Ps2 { events: Vec<Event> },
    #[serde(rename = "usb_hid_1_7")]
    Hid { usages: Vec<Usage> },
}

fn main_key(code: u8) -> Option<&'static str> {
    Some(match code {
        0x01 => "F9",
        0x03 => "F5",
        0x04 => "F3",
        0x05 => "F1",
        0x06 => "F2",
        0x07 => "F12",
        0x09 => "F10",
        0x0a => "F8",
        0x0b => "F6",
        0x0c => "F4",
        0x0d => "Tab",
        0x0e => "Grave",
        0x11 => "Left Alt",
        0x12 => "Left Shift",
        0x13 => "Kana",
        0x14 => "Left Control",
        0x15 => "Q",
        0x16 => "1",
        0x1a => "Z",
        0x1b => "S",
        0x1c => "A",
        0x1d => "W",
        0x1e => "2",
        0x21 => "C",
        0x22 => "X",
        0x23 => "D",
        0x24 => "E",
        0x25 => "4",
        0x26 => "3",
        0x29 => "Space",
        0x2a => "V",
        0x2b => "F",
        0x2c => "T",
        0x2d => "R",
        0x2e => "5",
        0x31 => "N",
        0x32 => "B",
        0x33 => "H",
        0x34 => "G",
        0x35 => "Y",
        0x36 => "6",
        0x3a => "M",
        0x3b => "J",
        0x3c => "U",
        0x3d => "7",
        0x3e => "8",
        0x41 => "Comma",
        0x42 => "K",
        0x43 => "I",
        0x44 => "O",
        0x45 => "0",
        0x46 => "9",
        0x49 => "Period",
        0x4a => "Slash",
        0x4b => "L",
        0x4c => "Semicolon",
        0x4d => "P",
        0x4e => "Minus",
        0x51 => "International 1",
        0x52 => "Apostrophe",
        0x54 => "Left Bracket",
        0x55 => "Equals",
        0x58 => "Caps Lock",
        0x59 => "Right Shift",
        0x5a => "Enter",
        0x5b => "Right Bracket",
        0x5d => "Backslash",
        0x61 => "ISO Backslash",
        0x64 => "Convert",
        0x66 => "Backspace",
        0x67 => "Nonconvert",
        0x69 => "Keypad 1",
        0x6a => "Yen",
        0x6b => "Keypad 4",
        0x6c => "Keypad 7",
        0x70 => "Keypad 0",
        0x71 => "Keypad Decimal",
        0x72 => "Keypad 2",
        0x73 => "Keypad 5",
        0x74 => "Keypad 6",
        0x75 => "Keypad 8",
        0x76 => "Escape",
        0x77 => "Num Lock",
        0x78 => "F11",
        0x79 => "Keypad Plus",
        0x7a => "Keypad 3",
        0x7b => "Keypad Minus",
        0x7c => "Keypad Multiply",
        0x7d => "Keypad 9",
        0x7e => "Scroll Lock",
        0x83 => "F7",
        0x84 => "SysRq",
        _ => return None,
    })
}

fn extended_key(code: u8) -> Option<&'static str> {
    Some(match code {
        0x10 => "Media Search",
        0x11 => "Right Alt",
        0x14 => "Right Control",
        0x15 => "Media Previous",
        0x18 => "Media Favorites",
        0x1f => "Left GUI",
        0x20 => "Media Refresh",
        0x21 => "Media Volume Down",
        0x23 => "Media Mute",
        0x27 => "Right GUI",
        0x28 => "Media Stop Browser",
        0x2b => "Media Calculator",
        0x2f => "Application",
        0x30 => "Media Forward",
        0x32 => "Media Volume Up",
        0x34 => "Media Play/Pause",
        0x37 => "Power",
        0x38 => "Media Back",
        0x3a => "Media Home",
        0x3b => "Media Stop",
        0x3f => "Sleep",
        0x40 => "Media Computer",
        0x48 => "Media Mail",
        0x4a => "Keypad Divide",
        0x4d => "Media Next",
        0x50 => "Media Select",
        0x5a => "Keypad Enter",
        0x5e => "Wake",
        0x69 => "End",
        0x6b => "Arrow Left",
        0x6c => "Home",
        0x70 => "Insert",
        0x71 => "Delete",
        0x72 => "Arrow Down",
        0x74 => "Arrow Right",
        0x75 => "Arrow Up",
        0x7a => "Page Down",
        0x7d => "Page Up",
        0x7e => "Break",
        _ => return None,
    })
}

/// Parse named Set 2 events. Raw mode admits unknown codes, but still checks prefix framing.
pub fn ps2(data: &[u8], allow_unknown: bool) -> Result<Report, OperationError> {
    bound(data, 65536)?;
    let mut offset = 0;
    let mut events = Vec::new();
    while let Some(&first) = data.get(offset) {
        let tail = &data[offset..];
        let sequence = match (first, tail.get(1..3)) {
            (0xe1, _) => Some((PAUSE, "Pause", Action::Pulse)),
            (0xe0, _) if tail.get(1) == Some(&0x12) => {
                Some((PRINT_MAKE, "Print Screen", Action::Make))
            }
            (0xe0, Some([0xf0, 0x7c])) => Some((PRINT_BREAK, "Print Screen", Action::Break)),
            _ => None,
        };
        let (size, key, action) = if let Some((sequence, key, action)) = sequence {
            if !tail.starts_with(sequence) {
                return Err(invalid(
                    offset,
                    "invalid or incomplete Set 2 special sequence",
                ));
            }
            (sequence.len(), Some(key), action)
        } else {
            let extended = first == 0xe0;
            let length = usize::from(extended);
            let released = slice(data, offset + length, 1)?[0] == 0xf0;
            let code_offset = offset + length + usize::from(released);
            let code = slice(data, code_offset, 1)?[0];
            if matches!(code, 0xe0 | 0xe1 | 0xf0) {
                return Err(invalid(code_offset, "misplaced Set 2 prefix"));
            }
            let key = if extended {
                extended_key(code)
            } else {
                main_key(code)
            };
            let action = match (key, released, allow_unknown) {
                (None, _, false) => return Err(invalid(code_offset, "unassigned Set 2 key code")),
                (None, _, true) => Action::Unknown,
                (Some(_), true, _) => Action::Break,
                (Some(_), false, _) => Action::Make,
            };
            (code_offset - offset + 1, key, action)
        };
        events.push(Event {
            offset: offset as u32,
            raw_hex: encoding::hex_encode(&tail[..size]),
            key,
            action,
        });
        offset += size;
    }
    Ok(Report::Ps2 { events })
}

/// Resolve exact USB-IF Keyboard/Keypad names or retain caller-requested raw usages.
pub fn hid(ids: &[u16], allow_unknown: bool) -> Result<Report, OperationError> {
    if ids.len() > 65536 {
        return Err(resource("USB HID batch exceeds 65536 usages"));
    }
    let usages = ids
        .iter()
        .enumerate()
        .map(|(offset, &id)| {
            let name = USAGES.get(usize::from(id)).copied().flatten();
            if name.is_none() && !allow_unknown {
                return Err(invalid(offset, "reserved USB HID Keyboard/Keypad usage"));
            }
            Ok(Usage { id, name })
        })
        .collect::<Result<_, _>>()?;
    Ok(Report::Hid { usages })
}
