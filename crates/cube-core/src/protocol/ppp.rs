//! RFC 1662 framing over supplied bytes and explicitly packed transmission bits.
use super::{MIB, Result, invalid, limit, parameter};
use crc::{CRC_16_IBM_SDLC, Crc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

const FLAG: u8 = 0x7e;
const ESCAPE: u8 = 0x7d;
const FCS: Crc<u16> = Crc::<u16>::new(&CRC_16_IBM_SDLC);

#[derive(Debug, Clone, Copy, Deserialize, JsonSchema)]
#[serde(tag = "profile", rename_all = "snake_case", deny_unknown_fields)]
pub enum Transport {
    Octets {
        #[serde(default = "accm_all")]
        accm: u32,
    },
    Bits {
        bit_order: BitOrder,
    },
}

const fn accm_all() -> u32 {
    u32::MAX
}

#[derive(Debug, Clone, Copy, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum BitOrder {
    LsbFirst,
    MsbFirst,
}

#[derive(Debug, Clone, Copy, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Options {
    pub transport: Transport,
    #[serde(default)]
    pub address_control_compression: bool,
    #[serde(default)]
    pub protocol_compression: bool,
}

#[derive(Debug, Clone, Copy, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EncodeOptions {
    pub framing: Options,
    pub protocol: u16,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct Frame {
    pub start: usize,
    pub end: usize,
    pub protocol: u16,
    pub address_control_compressed: bool,
    pub protocol_compressed: bool,
    pub fcs16: u16,
    pub payload: Vec<u8>,
}

fn protocol_valid(value: u16) -> bool {
    value & 0x0101 == 1 && value != 0xff
}

fn mapped(byte: u8, accm: u32) -> bool {
    byte < 32 && accm & (1u32 << byte) != 0
}

fn body(payload: &[u8], protocol: u16, options: Options) -> Result<Vec<u8>> {
    limit(payload.len(), MIB)?;
    if !protocol_valid(protocol) {
        return Err(parameter("protocol", "invalid PPP protocol value"));
    }
    if protocol == 0xc021 && options.address_control_compression {
        return Err(parameter(
            "address_control_compression",
            "PPP LCP requires address and control fields",
        ));
    }
    let mut body = Vec::with_capacity(payload.len() + 6);
    if !options.address_control_compression {
        body.extend_from_slice(&[255, 3]);
    }
    let [high, low] = protocol.to_be_bytes();
    if high != 0 || !options.protocol_compression {
        body.push(high);
    }
    body.push(low);
    body.extend_from_slice(payload);
    if body.len() < 2 {
        return Err(parameter(
            "protocol_compression",
            "PPP FCS-16 framing requires at least four octets",
        ));
    }
    body.extend_from_slice(&FCS.checksum(&body).to_le_bytes());
    Ok(body)
}

struct Writer {
    data: Vec<u8>,
    bits: usize,
    order: BitOrder,
}

impl Writer {
    fn push(&mut self, bit: u8) {
        let position = self.bits % 8;
        if position == 0 {
            self.data.push(0);
        }
        let shift = match self.order {
            BitOrder::LsbFirst => position,
            BitOrder::MsbFirst => 7 - position,
        };
        *self.data.last_mut().expect("bit has an octet") |= bit << shift;
        self.bits += 1;
    }

    fn flag(&mut self) {
        for shift in 0..8 {
            self.push(FLAG >> shift & 1);
        }
    }
}

/// Encode a frame and return bytes plus an explicit valid bit count.
pub fn encode(payload: &[u8], protocol: u16, options: Options) -> Result<(Vec<u8>, usize)> {
    let raw = body(payload, protocol, options)?;
    match options.transport {
        Transport::Octets { accm } => {
            let mut frame = Vec::with_capacity(2 + 2 * raw.len());
            frame.push(FLAG);
            for byte in raw {
                if matches!(byte, FLAG | ESCAPE) || mapped(byte, accm) {
                    frame.extend_from_slice(&[ESCAPE, byte ^ 0x20]);
                } else {
                    frame.push(byte);
                }
            }
            frame.push(FLAG);
            let bits = frame.len() * 8;
            Ok((frame, bits))
        }
        Transport::Bits { bit_order } => {
            let mut writer = Writer {
                data: Vec::new(),
                bits: 0,
                order: bit_order,
            };
            writer.flag();
            let mut ones = 0;
            for byte in raw {
                for shift in 0..8 {
                    let bit = byte >> shift & 1;
                    writer.push(bit);
                    ones = if bit == 1 { ones + 1 } else { 0 };
                    if ones == 5 {
                        writer.push(0);
                        ones = 0;
                    }
                }
            }
            writer.flag();
            Ok((writer.data, writer.bits))
        }
    }
}

fn frame(raw: &[u8], start: usize, end: usize, options: Options) -> Result<Frame> {
    let data = raw
        .get(..raw.len().saturating_sub(2))
        .filter(|_| raw.len() >= 4)
        .ok_or_else(|| invalid(start, "PPP frame is too short for fields and FCS-16"))?;
    let fcs16 = u16::from_le_bytes([raw[data.len()], raw[data.len() + 1]]);
    if FCS.checksum(data) != fcs16 {
        return Err(invalid(start, "PPP FCS-16 mismatch"));
    }
    let (fields, acfc) = if let Some(fields) = data.strip_prefix(&[255, 3]) {
        (fields, false)
    } else if options.address_control_compression {
        (data, true)
    } else {
        return Err(invalid(start, "missing PPP address and control fields"));
    };
    let (first, rest) = fields
        .split_first()
        .ok_or_else(|| invalid(start, "missing PPP protocol field"))?;
    let (protocol, payload, pfc) = if first & 1 != 0 {
        if !options.protocol_compression {
            return Err(invalid(start, "unexpected compressed PPP protocol field"));
        }
        (u16::from(*first), rest, true)
    } else {
        let (low, payload) = rest
            .split_first()
            .ok_or_else(|| invalid(start, "truncated PPP protocol field"))?;
        (u16::from_be_bytes([*first, *low]), payload, false)
    };
    if !protocol_valid(protocol) {
        return Err(invalid(start, "invalid PPP protocol field"));
    }
    if protocol == 0xc021 && acfc {
        return Err(invalid(
            start,
            "PPP LCP requires address and control fields",
        ));
    }
    Ok(Frame {
        start,
        end,
        protocol,
        address_control_compressed: acfc,
        protocol_compressed: pfc,
        fcs16,
        payload: payload.into(),
    })
}

struct Frames {
    frames: Vec<Frame>,
    remaining: usize,
}

impl Frames {
    fn add(&mut self, body: &[u8], start: usize, end: usize, options: Options) -> Result<()> {
        if body.is_empty() {
            return Ok(());
        }
        limit(self.frames.len() + 1, 65_536)?;
        let frame = frame(body, start, end, options)?;
        let size = serde_json::to_vec(&frame)
            .expect("finite numeric PPP records")
            .len()
            + 1;
        limit(size, self.remaining)?;
        self.remaining -= size;
        self.frames.push(frame);
        Ok(())
    }
}

fn octets(input: &[u8], accm: u32, options: Options, frames: &mut Frames) -> Result<()> {
    if input.first() != Some(&FLAG) {
        return Err(invalid(0, "missing initial PPP flag"));
    }
    let mut start = 0;
    let mut raw = Vec::new();
    let mut escaped = false;
    for (offset, &byte) in input.iter().enumerate().skip(1) {
        if byte == FLAG {
            if escaped {
                return Err(invalid(offset, "octet-stuffed PPP abort"));
            }
            frames.add(&raw, start, offset + 1, options)?;
            raw.clear();
            start = offset;
        } else if mapped(byte, accm) {
            // The receive ACCM applies to octets before escape removal and FCS.
            continue;
        } else if escaped {
            raw.push(byte ^ 0x20);
            escaped = false;
        } else if byte == ESCAPE {
            escaped = true;
        } else {
            raw.push(byte);
        }
    }
    if start + 1 != input.len() {
        return Err(invalid(input.len(), "incomplete octet-stuffed PPP frame"));
    }
    Ok(())
}

fn destuff(bits: impl Iterator<Item = u8>, start: usize) -> Result<Vec<u8>> {
    let mut raw = Vec::new();
    let mut assembled = 0;
    let mut used = 0;
    let mut ones = 0;
    for (position, bit) in bits.enumerate() {
        if ones == 5 {
            if bit != 0 {
                return Err(invalid(start + position, "malformed PPP stuffed bit"));
            }
            ones = 0;
            continue;
        }
        ones = if bit == 1 { ones + 1 } else { 0 };
        assembled |= bit << used;
        used += 1;
        if used == 8 {
            raw.push(assembled);
            assembled = 0;
            used = 0;
        }
    }
    if used != 0 || ones == 5 {
        return Err(invalid(start, "incomplete bit-stuffed PPP frame"));
    }
    Ok(raw)
}

fn bits(
    input: &[u8],
    count: usize,
    order: BitOrder,
    options: Options,
    frames: &mut Frames,
) -> Result<()> {
    if count.div_ceil(8) != input.len() {
        return Err(parameter(
            "valid_bits",
            "PPP bit extent does not match bytes",
        ));
    }
    let bit_at = |position: usize| {
        let shift = match order {
            BitOrder::LsbFirst => position % 8,
            BitOrder::MsbFirst => 7 - position % 8,
        };
        input[position / 8] >> shift & 1
    };
    if (count..input.len() * 8).any(|position| bit_at(position) != 0) {
        return Err(invalid(count, "nonzero PPP transport padding"));
    }
    if count < 8 || (0..8).any(|position| bit_at(position) != FLAG >> position & 1) {
        return Err(invalid(0, "missing initial PPP bit flag"));
    }
    let mut start = 0;
    let mut rolling = 0;
    let mut ones = 0;
    for position in 8..count {
        let bit = bit_at(position);
        rolling = (rolling << 1) | bit;
        ones = if bit == 1 { ones + 1 } else { 0 };
        if ones == 7 {
            return Err(invalid(position, "bit-stuffed PPP abort"));
        }
        if position >= start + 15 && rolling == FLAG {
            let end = position + 1;
            let raw = destuff((start + 8..end - 8).map(bit_at), start + 8)?;
            frames.add(&raw, start, end, options)?;
            start = end - 8;
        }
    }
    if start + 8 != count {
        return Err(invalid(count, "incomplete bit-stuffed PPP frame"));
    }
    Ok(())
}

/// Decode all complete frames. Byte or bit spans include both delimiters.
pub fn decode(input: &[u8], valid_bits: Option<usize>, options: Options) -> Result<Vec<Frame>> {
    limit(input.len(), MIB)?;
    let mut frames = Frames {
        frames: Vec::new(),
        remaining: 4 * MIB - 32,
    };
    match options.transport {
        Transport::Octets { accm } => {
            if valid_bits.is_some() && valid_bits != Some(input.len() * 8) {
                return Err(parameter(
                    "valid_bits",
                    "octet framing requires a whole-byte extent",
                ));
            }
            octets(input, accm, options, &mut frames)?;
        }
        Transport::Bits { bit_order } => bits(
            input,
            valid_bits.ok_or_else(|| {
                parameter(
                    "valid_bits",
                    "bit framing requires an explicit valid bit count",
                )
            })?,
            bit_order,
            options,
            &mut frames,
        )?,
    }
    Ok(frames.frames)
}
