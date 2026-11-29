//! TS 23.040 V18.0.0 SMS-SUBMIT and SMS-DELIVER wire records.
use super::{MIB, Result, gsm, invalid, limit, parameter};
use crate::errors::{ErrorCode, OperationError};
use chrono::NaiveDate;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

const MAX_USER: usize = 140;
const MAX_TPDU: usize = 255;
const MAX_PDU: usize = MAX_TPDU + 12;

#[derive(Clone, Copy, Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Options {
    pub smsc_present: bool,
}

#[derive(Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Address {
    pub type_of_address: u8,
    pub value: String,
}

#[derive(Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Timestamp {
    pub year: u8,
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
    pub timezone_quarters: i8,
}

#[derive(Debug, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "format", rename_all = "snake_case", deny_unknown_fields)]
pub enum Enhanced {
    None,
    Relative { code: u8 },
    Seconds { seconds: u8 },
    Clock { hours: u8, minutes: u8, seconds: u8 },
}

#[derive(Debug, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "format", rename_all = "snake_case", deny_unknown_fields)]
pub enum Validity {
    Relative { code: u8 },
    Absolute { timestamp: Timestamp },
    Enhanced { single_shot: bool, value: Enhanced },
}

#[derive(Debug, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Tpdu {
    Submit {
        first_octet: u8,
        reference: u8,
        validity: Option<Validity>,
    },
    Deliver {
        first_octet: u8,
        timestamp: Timestamp,
    },
}

#[derive(Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct InformationElement {
    pub id: u8,
    #[schemars(length(max = 137))]
    pub data: Vec<u8>,
}

#[derive(Debug, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum UserData {
    Gsm7 {
        text: String,
    },
    Octets {
        #[schemars(length(max = 140))]
        bytes: Vec<u8>,
    },
    Ucs2 {
        text: String,
    },
}

#[derive(Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Message {
    pub smsc: Option<Address>,
    pub tpdu: Tpdu,
    pub address: Address,
    pub pid: u8,
    pub dcs: u8,
    #[schemars(length(max = 69))]
    pub header: Option<Vec<InformationElement>>,
    pub user_data: UserData,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct Messages(#[schemars(length(max = 128))] pub Vec<Message>);

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(transparent)]
pub struct MessageBatch(#[schemars(length(max = 128))] pub Vec<Message>);

struct Cursor<'a> {
    bytes: &'a [u8],
    at: usize,
    base: usize,
}

impl<'a> Cursor<'a> {
    fn new(bytes: &'a [u8], base: usize) -> Self {
        Self { bytes, at: 0, base }
    }
    fn offset(&self) -> usize {
        self.base + self.at
    }
    fn rest(&self) -> &'a [u8] {
        &self.bytes[self.at..]
    }
    fn take(&mut self, length: usize) -> Result<&'a [u8]> {
        let end = self.at + length;
        let bytes = self
            .bytes
            .get(self.at..end)
            .ok_or_else(|| invalid(self.offset(), "truncated SMS field"))?;
        self.at = end;
        Ok(bytes)
    }
    fn byte(&mut self) -> Result<u8> {
        Ok(self.take(1)?[0])
    }
}

fn unsupported(offset: usize, message: &str) -> OperationError {
    OperationError::new(ErrorCode::UnsupportedFormat, message).offset(offset as u64)
}

const DIGITS: &[u8; 15] = b"0123456789*#abc";

fn address_kind(toa: u8, offset: usize) -> Result<bool> {
    if toa & 0x80 == 0 {
        return Err(invalid(offset, "missing SMS address type marker"));
    }
    let ton = (toa >> 4) & 7;
    let plan = toa & 15;
    if ton == 7 || !matches!(plan, 0 | 1 | 3..=6 | 8..=10) || ton == 5 && plan != 0 {
        return Err(unsupported(
            offset,
            "unsupported SMS address type or numbering plan",
        ));
    }
    Ok(ton == 5)
}

fn numeric(raw: &[u8], count: usize, offset: usize) -> Result<String> {
    let mut value = String::with_capacity(count);
    for index in 0..count {
        let digit = (raw[index / 2] >> (index % 2 * 4)) & 15;
        let scalar = DIGITS
            .get(digit as usize)
            .ok_or_else(|| invalid(offset + index / 2, "unexpected SMS digit filler"))?;
        value.push(*scalar as char);
    }
    if !count.is_multiple_of(2) && raw.last().is_none_or(|byte| byte >> 4 != 15) {
        return Err(invalid(offset + count / 2, "missing SMS semi-octet filler"));
    }
    Ok(value)
}

fn address(reader: &mut Cursor<'_>) -> Result<Address> {
    let count = usize::from(reader.byte()?);
    limit(count, 20)?;
    let toa = reader.byte()?;
    let alpha = address_kind(toa, reader.offset() - 1)?;
    let offset = reader.offset();
    let raw = reader.take(count.div_ceil(2))?;
    let value = if alpha {
        let septets = count * 4 / 7;
        if (septets * 7).div_ceil(4) != count {
            return Err(invalid(offset, "invalid alphanumeric SMS address length"));
        }
        gsm::decode(
            &gsm::unpack(raw, septets, 0)
                .map_err(|_| invalid(offset, "invalid SMS address packing"))?,
        )
        .map_err(|_| invalid(offset, "invalid GSM SMS address alphabet"))?
    } else {
        numeric(raw, count, offset)?
    };
    Ok(Address {
        type_of_address: toa,
        value,
    })
}

fn service_centre(reader: &mut Cursor<'_>) -> Result<Option<Address>> {
    let length = usize::from(reader.byte()?);
    if length == 0 {
        return Ok(None);
    }
    limit(length, 11)?;
    let toa = reader.byte()?;
    if address_kind(toa, reader.offset() - 1)? {
        return Err(unsupported(
            reader.offset() - 1,
            "SMSC prefix requires a numeric address",
        ));
    }
    let offset = reader.offset();
    let bytes = reader.take(length - 1)?;
    let count = bytes.len() * 2 - usize::from(bytes.last().is_some_and(|byte| byte >> 4 == 15));
    if count == 0 {
        return Err(invalid(offset, "empty nondefault SMSC address"));
    }
    Ok(Some(Address {
        type_of_address: toa,
        value: numeric(bytes, count, offset)?,
    }))
}

fn address_wire(value: &Address, alpha_allowed: bool) -> Result<(usize, Vec<u8>)> {
    let alpha = address_kind(value.type_of_address, 0)?;
    if alpha {
        if !alpha_allowed {
            return Err(parameter("smsc", "SMSC prefix requires a numeric address"));
        }
        limit(value.value.len(), 44)?;
        let septets = gsm::encode(&value.value)?;
        let count = (septets.len() * 7).div_ceil(4);
        limit(count, 20)?;
        return Ok((count, gsm::pack(&septets, septets.len(), 0)?));
    }
    limit(value.value.len(), 20)?;
    let digits = value
        .value
        .bytes()
        .map(|byte| {
            DIGITS
                .iter()
                .position(|&digit| digit == byte)
                .map(|i| i as u8)
                .ok_or_else(|| parameter("address", "unsupported numeric SMS address symbol"))
        })
        .collect::<Result<Vec<_>>>()?;
    let bytes = digits
        .chunks(2)
        .map(|chunk| chunk[0] | chunk.get(1).copied().unwrap_or(15) << 4)
        .collect();
    Ok((digits.len(), bytes))
}

fn decimal(raw: u8, offset: usize) -> Result<u8> {
    let tens = raw & 15;
    let ones = raw >> 4;
    if tens > 9 || ones > 9 {
        return Err(invalid(offset, "invalid swapped decimal nibble"));
    }
    Ok(tens * 10 + ones)
}

fn swapped(value: u8) -> u8 {
    (value % 10) << 4 | (value / 10)
}

fn timestamp_wire(timestamp: &Timestamp, offset: usize) -> Result<[u8; 7]> {
    // The century is absent on wire. The 2000–2099 leap cycle verifies the
    // calendar shape without transforming the supplied two-digit year.
    let y = timestamp.year;
    let quarter = timestamp.timezone_quarters;
    let absolute = quarter.unsigned_abs();
    if y > 99
        || absolute > 79
        || NaiveDate::from_ymd_opt(
            2000 + i32::from(y),
            u32::from(timestamp.month),
            u32::from(timestamp.day),
        )
        .and_then(|day| {
            day.and_hms_opt(
                u32::from(timestamp.hour),
                u32::from(timestamp.minute),
                u32::from(timestamp.second),
            )
        })
        .is_none()
    {
        return Err(invalid(offset, "invalid SMS timestamp or time zone"));
    }
    Ok([
        swapped(y),
        swapped(timestamp.month),
        swapped(timestamp.day),
        swapped(timestamp.hour),
        swapped(timestamp.minute),
        swapped(timestamp.second),
        swapped(absolute) | if quarter < 0 { 8 } else { 0 },
    ])
}

fn timestamp(reader: &mut Cursor<'_>) -> Result<Timestamp> {
    let offset = reader.offset();
    let bytes = reader.take(7)?;
    let digit = |index: usize| decimal(bytes[index], offset + index);
    let quarter = decimal(bytes[6] & !8, offset + 6)? as i8;
    if bytes[6] & 8 != 0 && quarter == 0 {
        return Err(invalid(
            offset + 6,
            "noncanonical negative zero SMS time zone",
        ));
    }
    let value = Timestamp {
        year: digit(0)?,
        month: digit(1)?,
        day: digit(2)?,
        hour: digit(3)?,
        minute: digit(4)?,
        second: digit(5)?,
        timezone_quarters: if bytes[6] & 8 == 0 { quarter } else { -quarter },
    };
    timestamp_wire(&value, offset)?;
    Ok(value)
}

fn enhanced_wire(single_shot: bool, value: &Enhanced) -> Result<[u8; 7]> {
    let mut output = [0; 7];
    output[0] = match *value {
        Enhanced::None => 0,
        Enhanced::Relative { code } => {
            output[1] = code;
            1
        }
        Enhanced::Seconds { seconds } if seconds != 0 => {
            output[1] = seconds;
            2
        }
        Enhanced::Clock {
            hours,
            minutes,
            seconds,
        } if hours <= 99 && minutes <= 59 && seconds <= 59 => {
            output[1..4].copy_from_slice(&[swapped(hours), swapped(minutes), swapped(seconds)]);
            3
        }
        _ => return Err(parameter("validity", "invalid enhanced validity duration")),
    };
    if single_shot {
        output[0] |= 64;
    }
    Ok(output)
}

fn enhanced(reader: &mut Cursor<'_>) -> Result<Validity> {
    let offset = reader.offset();
    let bytes = reader.take(7)?;
    if bytes[0] & 0xb8 != 0 {
        return Err(unsupported(
            offset,
            "unsupported enhanced SMS validity flags",
        ));
    }
    let value = match bytes[0] & 7 {
        0 => Enhanced::None,
        1 => Enhanced::Relative { code: bytes[1] },
        2 => Enhanced::Seconds { seconds: bytes[1] },
        3 => Enhanced::Clock {
            hours: decimal(bytes[1], offset + 1)?,
            minutes: decimal(bytes[2], offset + 2)?,
            seconds: decimal(bytes[3], offset + 3)?,
        },
        _ => {
            return Err(unsupported(
                offset,
                "unsupported enhanced SMS validity format",
            ));
        }
    };
    let single_shot = bytes[0] & 64 != 0;
    if enhanced_wire(single_shot, &value)? != bytes {
        return Err(invalid(
            offset,
            "noncanonical enhanced SMS validity padding",
        ));
    }
    Ok(Validity::Enhanced { single_shot, value })
}

#[derive(Clone, Copy)]
enum Alphabet {
    Gsm,
    Octets,
    Ucs2,
}

fn alphabet(dcs: u8, offset: usize) -> Result<Alphabet> {
    match dcs {
        0x00 | 0x10..=0x13 => Ok(Alphabet::Gsm),
        0x04 | 0x14..=0x17 => Ok(Alphabet::Octets),
        0x08 | 0x18..=0x1b => Ok(Alphabet::Ucs2),
        _ => Err(unsupported(offset, "unsupported SMS data coding scheme")),
    }
}

fn header(
    raw: &mut Cursor<'_>,
    present: bool,
    alphabet: Alphabet,
) -> Result<Option<Vec<InformationElement>>> {
    if !present {
        return Ok(None);
    }
    let length = usize::from(raw.byte()?);
    let offset = raw.offset();
    let mut data = Cursor::new(raw.take(length)?, offset);
    let mut elements = Vec::new();
    while !data.rest().is_empty() {
        let id = data.byte()?;
        if matches!(alphabet, Alphabet::Gsm) && matches!(id, 0x24 | 0x25) {
            return Err(unsupported(
                data.offset() - 1,
                "national GSM shift tables require a separate profile",
            ));
        }
        let length = usize::from(data.byte()?);
        elements.push(InformationElement {
            id,
            data: data.take(length)?.into(),
        });
    }
    Ok(Some(elements))
}

fn header_wire(elements: Option<&[InformationElement]>, alphabet: Alphabet) -> Result<Vec<u8>> {
    let Some(elements) = elements else {
        return Ok(Vec::new());
    };
    limit(elements.len(), 69)?;
    let mut bytes = vec![0];
    for element in elements {
        if matches!(alphabet, Alphabet::Gsm) && matches!(element.id, 0x24 | 0x25) {
            return Err(unsupported(
                0,
                "national GSM shift tables require a separate profile",
            ));
        }
        limit(
            bytes
                .len()
                .saturating_add(2)
                .saturating_add(element.data.len()),
            MAX_USER,
        )?;
        bytes.extend_from_slice(&[element.id, element.data.len() as u8]);
        bytes.extend_from_slice(&element.data);
    }
    bytes[0] = (bytes.len() - 1) as u8;
    Ok(bytes)
}

fn data_decode(raw: &Cursor<'_>, letters: usize, alphabet: Alphabet) -> Result<UserData> {
    let offset = raw.offset();
    let body = raw.rest();
    Ok(match alphabet {
        Alphabet::Gsm => {
            let header_count = (raw.at * 8).div_ceil(7);
            let fill = (header_count * 7 - raw.at * 8) as u8;
            let count = letters
                .checked_sub(header_count)
                .ok_or_else(|| invalid(offset, "SMS user length is shorter than its header"))?;
            let septets = gsm::unpack(body, count, fill)
                .map_err(|_| invalid(offset, "invalid SMS septet extent or fill bits"))?;
            let text = gsm::decode(&septets)
                .map_err(|_| invalid(offset, "invalid SMS default alphabet code"))?;
            UserData::Gsm7 { text }
        }
        Alphabet::Octets => UserData::Octets { bytes: body.into() },
        Alphabet::Ucs2 => {
            let mut text = String::with_capacity(body.len());
            let (pairs, remainder) = body.as_chunks::<2>();
            for (index, &pair) in pairs.iter().enumerate() {
                let code = u16::from_be_bytes(pair);
                text.push(
                    char::from_u32(u32::from(code))
                        .ok_or_else(|| invalid(offset + 2 * index, "SMS UCS-2 surrogate"))?,
                );
            }
            if !remainder.is_empty() {
                return Err(invalid(offset + body.len() - 1, "odd SMS UCS-2 extent"));
            }
            UserData::Ucs2 { text }
        }
    })
}

fn data_encode(user: &UserData, alphabet: Alphabet, output: &mut Vec<u8>) -> Result<usize> {
    match (alphabet, user) {
        (Alphabet::Gsm, UserData::Gsm7 { text }) => {
            limit(text.len(), 4 * 160)?;
            let septets = gsm::encode(text)?;
            let header_count = (output.len() * 8).div_ceil(7);
            let fill = (header_count * 7 - output.len() * 8) as u8;
            let count = header_count + septets.len();
            limit(count, 160)?;
            output.extend_from_slice(&gsm::pack(&septets, septets.len(), fill)?);
            Ok(count)
        }
        (Alphabet::Octets, UserData::Octets { bytes }) => {
            limit(bytes.len(), MAX_USER - output.len())?;
            output.extend_from_slice(bytes);
            Ok(output.len())
        }
        (Alphabet::Ucs2, UserData::Ucs2 { text }) => {
            limit(text.len(), 3 * MAX_USER / 2)?;
            for ch in text.chars() {
                let value = u16::try_from(ch as u32)
                    .map_err(|_| parameter("user_data", "SMS UCS-2 accepts only BMP scalars"))?;
                limit(output.len() + 2, MAX_USER)?;
                output.extend_from_slice(&value.to_be_bytes());
            }
            Ok(output.len())
        }
        _ => Err(parameter("user_data", "SMS data kind differs from DCS")),
    }
}

/// Decode a single bounded SMS PDU with an explicit SMSC prefix choice.
pub fn decode(input: &[u8], options: Options) -> Result<Message> {
    limit(input.len(), MAX_PDU)?;
    let mut reader = Cursor::new(input, 0);
    let smsc = if options.smsc_present {
        service_centre(&mut reader)?
    } else {
        None
    };
    limit(reader.rest().len(), MAX_TPDU)?;
    let start = reader.offset();
    let first_octet = reader.byte()?;
    let kind = first_octet & 3;
    let reference = match kind {
        0 => None,
        1 => Some(reader.byte()?),
        _ => {
            return Err(unsupported(
                start,
                "only SMS-SUBMIT and SMS-DELIVER are supported",
            ));
        }
    };
    let address = address(&mut reader)?;
    let pid = reader.byte()?;
    let dcs = reader.byte()?;
    let coding = alphabet(dcs, reader.offset() - 1)?;
    let tpdu = if let Some(reference) = reference {
        let validity = match (first_octet >> 3) & 3 {
            0 => None,
            1 => Some(enhanced(&mut reader)?),
            2 => Some(Validity::Relative {
                code: reader.byte()?,
            }),
            _ => Some(Validity::Absolute {
                timestamp: timestamp(&mut reader)?,
            }),
        };
        Tpdu::Submit {
            first_octet,
            reference,
            validity,
        }
    } else {
        if first_octet & 0x10 != 0 {
            return Err(invalid(start, "reserved SMS-DELIVER flag"));
        }
        Tpdu::Deliver {
            first_octet,
            timestamp: timestamp(&mut reader)?,
        }
    };
    let count = usize::from(reader.byte()?);
    let length = match coding {
        Alphabet::Gsm => (count * 7).div_ceil(8),
        _ => count,
    };
    limit(length, MAX_USER)?;
    let offset = reader.offset();
    let mut user = Cursor::new(reader.take(length)?, offset);
    if !reader.rest().is_empty() {
        return Err(invalid(reader.offset(), "trailing SMS data beyond UDL"));
    }
    let header = header(&mut user, first_octet & 64 != 0, coding)?;
    let user_data = data_decode(&user, count, coding)?;
    Ok(Message {
        smsc,
        tpdu,
        address,
        pid,
        dcs,
        header,
        user_data,
    })
}

fn encode_time(tpdu: &Tpdu, output: &mut Vec<u8>) -> Result<(u8, Option<u8>)> {
    Ok(match tpdu {
        Tpdu::Submit {
            first_octet,
            reference,
            validity,
        } => {
            let format = match validity {
                None => 0,
                Some(Validity::Relative { code }) => {
                    output.push(*code);
                    2
                }
                Some(Validity::Absolute { timestamp }) => {
                    output.extend_from_slice(&timestamp_wire(timestamp, 0)?);
                    3
                }
                Some(Validity::Enhanced { single_shot, value }) => {
                    output.extend_from_slice(&enhanced_wire(*single_shot, value)?);
                    1
                }
            };
            if first_octet & 3 != 1 || (first_octet >> 3) & 3 != format {
                return Err(parameter(
                    "tpdu",
                    "SMS-SUBMIT flags disagree with its header",
                ));
            }
            (*first_octet, Some(*reference))
        }
        Tpdu::Deliver {
            first_octet,
            timestamp,
        } => {
            if first_octet & 0x13 != 0 {
                return Err(parameter("tpdu", "invalid SMS-DELIVER flags"));
            }
            output.extend_from_slice(&timestamp_wire(timestamp, 0)?);
            (*first_octet, None)
        }
    })
}

/// Serialize the canonical supported SMS PDU exactly.
pub fn encode(value: &Message, options: Options) -> Result<Vec<u8>> {
    let mut output = Vec::new();
    if options.smsc_present {
        if let Some(address) = &value.smsc {
            let (count, bytes) = address_wire(address, false)?;
            if count == 0 {
                return Err(parameter("smsc", "empty nondefault SMSC address"));
            }
            output.extend_from_slice(&[(bytes.len() + 1) as u8, address.type_of_address]);
            output.extend_from_slice(&bytes);
        } else {
            output.push(0);
        }
    } else if value.smsc.is_some() {
        return Err(parameter(
            "smsc_present",
            "SMSC address needs an enabled prefix",
        ));
    }
    let start = output.len();
    let mut validity = Vec::new();
    let (first, reference) = encode_time(&value.tpdu, &mut validity)?;
    if (first & 64 != 0) != value.header.is_some() {
        return Err(parameter(
            "header",
            "SMS header presence differs from the indicator",
        ));
    }
    output.push(first);
    output.extend(reference);
    let (count, address) = address_wire(&value.address, true)?;
    output.extend_from_slice(&[count as u8, value.address.type_of_address]);
    output.extend_from_slice(&address);
    output.extend_from_slice(&[value.pid, value.dcs]);
    output.extend_from_slice(&validity);
    let coding = alphabet(value.dcs, output.len() - validity.len() - 1)?;
    let mut user = header_wire(value.header.as_deref(), coding)?;
    let count = data_encode(&value.user_data, coding, &mut user)?;
    limit(user.len(), MAX_USER)?;
    output.push(count as u8);
    output.extend_from_slice(&user);
    limit(output.len() - start, MAX_TPDU)?;
    Ok(output)
}

/// Decode at most 128 independent PDUs and bound their aggregate typed output.
pub fn decode_batch<'a>(
    input: impl ExactSizeIterator<Item = &'a [u8]>,
    options: Options,
) -> Result<Messages> {
    limit(input.len(), 128)?;
    let output = Messages(
        input
            .map(|pdu| decode(pdu, options))
            .collect::<Result<_>>()?,
    );
    let bytes = serde_json::to_vec(&output).expect("SMS report has finite fields");
    limit(bytes.len(), MIB)?;
    Ok(output)
}
