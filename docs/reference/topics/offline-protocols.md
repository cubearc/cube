# Offline protocols and web formats

Supply one of the profiles below through `cube protocol profile`, native Python
`execute_protocol_profile`, or JavaScript `cube.execute` with version 1. Rust
callers can use the functions in `cube_core::protocol`. The
[operation contracts](../operations.md) list the named ports and exact schemas.
All parsers operate in memory on the data supplied by the caller.

| Profile | Inputs and results | Specification |
| --- | --- | --- |
| MIME Base64 | Byte input and output. Encoding wraps padded data at 76 columns with CRLF. Decoding accepts ASCII space, tab, CR and LF. | [RFC 2045 §6.8](https://www.rfc-editor.org/rfc/rfc2045#section-6.8) |
| Quoted-printable | Byte input and output. `text` preserves hard CRLF. `binary` escapes every CR and LF. Encoders use uppercase escapes, and decoders discard literal transport-added trailing spaces and tabs. | [RFC 2045 §6.7](https://www.rfc-editor.org/rfc/rfc2045#section-6.7) |
| SLIP | Byte payloads with independent `leading_end` and `trailing_end` options. Decode returns the first payload and the exact number of consumed octets, including selected delimiters. An empty frame remains observable. | [RFC 1055](https://www.rfc-editor.org/rfc/rfc1055) |
| COBS | One byte record. Set `delimited` for a zero-terminated record. A long nonzero run uses original COBS blocks with up to 254 data octets each. | [Cheshire and Baker, 1999](https://www.stuartcheshire.org/papers/COBSforToN.pdf) |
| PPP | Explicit octet stuffing with ACCM or bit stuffing with a selected storage bit order. The decoder checks FCS-16 and reports framing positions and header compression. | [RFC 1662](https://www.rfc-editor.org/rfc/rfc1662) |
| Punycode | One Unicode scalar string or one ASCII Bootstring payload. Set `prefix` for the literal `xn--` wrapper. The raw conversion preserves case and scalar order. | [RFC 3492](https://www.rfc-editor.org/rfc/rfc3492) |
| URI or URL | Set `profile` to `rfc3986` or `whatwg`. Both return the original input, components and canonical serialization. | [RFC 3986](https://www.rfc-editor.org/rfc/rfc3986), [WHATWG URL living standard](https://url.spec.whatwg.org/) |
| HTTP field section | Raw HTTP/1.1 field lines terminated by an empty CRLF line. The report keeps duplicate fields, input casing, raw and trimmed byte values and zero-based offsets. | [RFC 9110 §5](https://www.rfc-editor.org/rfc/rfc9110#section-5), [RFC 9112 §5](https://www.rfc-editor.org/rfc/rfc9112#section-5) |
| Timestamps | Batches of RFC 3339 strings or signed Unix counts. Conversions require an explicit unit and retain exact nanoseconds. | [RFC 3339](https://www.rfc-editor.org/rfc/rfc3339) |
| UUID and ULID | Batches of text or 16 network-order octets. UUID reports the version and variant. ULID reports the 48-bit millisecond timestamp and 80-bit randomness. | [RFC 9562](https://www.rfc-editor.org/rfc/rfc9562), [ULID specification](https://github.com/ulid/spec) |
| GSM 7-bit and SMS | Map text to unpacked septets separately from SMS bit packing. SMS-SUBMIT and SMS-DELIVER use explicit coding schemes and an explicit SMSC-prefix flag. | [TS 23.038 v18.0.0](https://www.etsi.org/deliver/etsi_ts/123000_123099/123038/18.00.00_60/ts_123038v180000p.pdf), [TS 23.040 v18.0.0](https://www.etsi.org/deliver/etsi_ts/123000_123099/123040/18.00.00_60/ts_123040v180000p.pdf) |

## Inspect addresses and field lines

RFC 3986 accepts absolute URIs and validates every percent escape. The WHATWG
profile accepts a relative URL only with an explicit absolute `base`. It
reports recoverable validation warnings, including malformed percent sequences
that remain parseable. The locked parsers are `fluent-uri 0.4.1`,
`url 2.5.8` and `idna 1.1.0` with ICU4X 2.4.0 compiled IDNA data. URL
resolution is limited to string processing. Supplying a `file:` URL leaves it
as text.

```sh
printf '%s' '{"inputs":{"input":"../bad%zz","base":"https://bücher.example/sub/"},"parameters":{"profile":"whatwg"}}' |
  cube protocol profile uri
```

The example serializes to `https://xn--bcher-kva.example/bad%zz`. Raw
`encoding.punycode.*` operations work on one scalar string and apply no IDNA
mapping or domain policy.

HTTP field input begins at the first field name. The empty line must be present
at the end of the input. Raw values exclude field names and CRLF. Set
`allow_obs_fold` for captured obsolete folding and inspect the original folded bytes and offsets. Keep private URIs, headers and SMS messages in trusted local
interfaces. Play requires explicit consent for private capture.

## Convert exact time and identifiers

RFC 3339 accepts years 0001–9999 and up to nine fractional digits. An unknown
offset `-00:00` is retained in the report and cannot be converted to Unix time.
The profile rejects leap seconds and any conversion that would lose
fractional precision. A parsed offset that crosses the representable UTC
calendar can still carry Unix seconds and nanoseconds. In canonical JSON,
integers outside the exact JavaScript safe range use signed decimal strings.

```sh
cube protocol profile unix-to-timestamps \
  --text '{"inputs":{"items":["-9223372036854775808"]},"parameters":{"unit":"nanoseconds"}}'
```

This example returns `1677-09-21T00:12:43.145224192Z`. UUID input uses
hyphenated hexadecimal and output is lowercase. ULID output uses 26 uppercase
Crockford characters and rejects overflow and alphabet aliases. Identifier
formatters accept arrays of 16 unsigned octets.

## Read framing and SMS evidence

For PPP octet framing use `{"transport":{"profile":"octets"}}`. The default
`accm` is `4294967295`. For PPP bit framing use
`{"transport":{"profile":"bits","bit_order":"lsb_first"}}` and pass `valid_bits`
from the encoder to the decoder. For encoding, put these transport settings
under `framing` beside the required `protocol` field. Positions measure bytes for octet framing and
bits for bit framing. Header compression is explicit and PPP link negotiation
is outside the profile.

For GSM packing, send the exact septet `count` with the optional `fill_bits`
in 0–6. A GSM extension character occupies two septets. The profile uses the
default/extension tables and SMS padding conventions. SMS operations validate
the semi-octet addresses, DCS, timestamps or validity period, UDH and user-data
length. Set `smsc_present` explicitly. Decode accepts one top-level byte port
or a batch of `{"base64":"..."}` byte records. Encode takes a batch of typed
messages and emits a byte list, plus an `output` byte port for a single result.
GSM 7-bit, 8-bit and UCS-2 are explicit forms. Each PDU stays independent,
including messages with concatenation information elements.

```python
from cube import execute_protocol_profile

wire = execute_protocol_profile(
    "binary.cobs.encode", {"input": bytes([0x11, 0, 0x22])}, {"delimited": True}
)["output"]
assert wire == bytes([2, 0x11, 2, 0x22, 0])
```

The nine linear pipeline adapters cover MIME Base64, quoted-printable, COBS,
SLIP encoding and Punycode. Their recipe limits apply to each stage in
addition to the operation contract. Structured reports use named direct ports.
