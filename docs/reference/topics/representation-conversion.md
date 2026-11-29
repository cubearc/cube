# Convert byte representations and character sets

Choose **representation conversion** to keep the underlying bytes. Choose
**charset transcoding** to keep the characters as the byte encoding changes.
Both operations require an explicit source and target.

## Convert representations

```sh
cube convert --from ascii --to hex --text 41
cube convert --from hex --to ascii --text 41
cube convert --from base64 --to hex --text AP8=
```

The results are `3431`, `A` and `00ff`. To interpret `41` as a hexadecimal
integer and obtain decimal `65`, use [integer radix conversion](../operations.md#numberbaseconvert).

Every listed format can be the source or target. The selected charset or block
length can limit which exact byte values a format can represent.

| Format names | Grammar |
| --- | --- |
| `raw` | Exact byte input and output, including zero bytes and line endings |
| `ascii`, `utf8` | Strict text boundaries, preserving the decoded bytes |
| `hex` | Two ASCII hex digits per byte. Input accepts either case. Output defaults to lowercase |
| `binary`, `octal` | Eight binary digits or three octal digits per byte. Defaults to a single ASCII space |
| `decimal`, `decimal_fixed` | One number from 0 to 255 per byte. The default decimal profile uses minimal digits. The fixed profile uses exactly three |
| `base32`, `base32hex` | Uppercase RFC 4648 alphabets with canonical padding by default |
| `base64`, `base64url` | Distinct RFC 4648 alphabets with canonical padding by default |
| `base58` | Case-sensitive Bitcoin alphabet. Each leading zero byte becomes a leading `1` |
| `ascii85`, `ascii85_bare` | Adobe Ascii85 with required outer markers or with bare groups, respectively |
| `z85` | ZeroMQ RFC 32 alphabet. Exactly four bytes per five symbols |
| `base85_rfc1924_blocks` | The RFC 1924 alphabet applied to independent four-byte big-endian blocks. On a short final block, right-pad with zero bytes, encode, and keep bytes-in-block plus one symbols |
| `crockford_base32_bytes` | The Crockford alphabet applied to an unpadded stream of five-bit groups, most significant bit first |

The RFC 1924 block stream matches canonical unpadded CPython 3.12
`b85encode` output for bytes. RFC 1924 itself defines one 128-bit value for
IPv6. The block stream uses independent 32-bit values. [RFC 1924](https://www.rfc-editor.org/rfc/rfc1924.html), [CPython 3.12 source](https://github.com/python/cpython/blob/v3.12.0/Lib/base64.py), [ZeroMQ RFC 32](https://rfc.zeromq.org/spec/32/)

### Select input tolerance and output spelling

Strict is the default. The `relaxed` preset ignores ASCII space and bytes
09 through 0D in bases and hex, accepts entirely omitted RFC 4648 padding,
and folds lowercase standard Base32. In the Crockford byte profile it also
accepts the selected ASCII aliases and ignores hyphens. Unicode whitespace
and other symbols still fail. Token and plain text grammars retain their
separators and content.

Supply a JSON object with `--source-options` and `--target-options` to
override the preset. The effective policies are visible with `--json`.

| Where it applies | Explicit choices |
| --- | --- |
| Encoded bases or hex | Source `whitespace` is `reject` or `ignore_ascii` |
| RFC 4648 | Source `padding` is `require`, `allow_missing` or `forbid`. Target `padding` is `include` or `omit` |
| Hex | Source `allow_hex_prefix` enables one leading `0x` or `0X` after whitespace processing. Target `hex_case` is `lower` or `upper` |
| Standard Base32 | Source `lowercase_base32` explicitly enables or disables folding |
| Crockford bytes | Source `crockford_aliases` and `crockford_hyphens` independently control aliases and separators |
| Byte tokens | Each side can select `space`, `comma`, `colon` or `compact` using `separator`. Compact requires fixed width. `allow_decimal_leading_zeros` applies to decimal source tokens and permits up to three digits |

For example, the following command reports `666f`, with an original source
position for the added padding.

```sh
cube convert --from base64 --to hex --policy relaxed --text Zm8 --json
```

Padding occurs only at the end. Unused tail bits must be zero. An explicit
`false` overrides any active preset and irrelevant options are rejected.
The report retains at most 256 normalization events, their total and a
truncation flag. Event offsets refer to original transport bytes. A target
charset error identifies the original start of the symbol or group contributing
the offending byte.

### Crockford Base32 bytes

The author’s 2019-03-04 specification describes number notation. Cube’s
`crockford_base32_bytes` profile uses its uppercase alphabet with the
octet bit-packing rules of RFC 4648. Every input byte keeps its position, including
leading zeros. Empty bytes produce empty text. The final symbol pads unused
bits with zeros, and the decoder rejects nonzero unused bits and impossible
lengths. No padding or checksum symbol is used. Strict accepts the canonical
alphabet only. When aliases are enabled, ASCII lowercase folds to uppercase,
`O` maps to `0`, and `I` and `L` map to `1`. Hyphen tolerance is independent.
Use [the UUID and ULID profiles](offline-protocols.md) for fixed-width identifiers.
[Crockford specification](https://www.crockford.com/base32.html), [RFC 4648](https://www.rfc-editor.org/rfc/rfc4648.html)

| Bytes in hex | Crockford byte text |
| --- | --- |
| Empty | Empty |
| `00` | `00` |
| `00ff` | `03ZG` |
| `666f6f` | `CSQPY` |

### Source and size limits

Use `--text` for an inline UTF-8 literal, `--input` for a regular file, or omit
both to read stdin. A textual source reads valid UTF-8 before applying the format
grammar. A raw source takes its bytes verbatim. Raw output goes to stdout with
no added newline. Use `--output` for a new destination, or `--json` to include
the typed payload and the report. JSON spells a binary value as an object
containing canonical Base64. No file is created when conversion fails.

The input transport and decoded value are capped at 1 MiB. Output has a
16 MiB hard ceiling, with tighter format or runtime limits when applicable.
For example, binary text uses at most 9 MiB minus one byte. Base58 accepts up
to 4,096 bytes or 5,653 encoded characters and charges the squared input
length or byte count. Other profiles charge linear work. The default total
work cap is 64 Mi units and `--max-work` can lower it. Core holds the input,
a normalization buffer, the decoded payload and the bounded output. Host
serialization and Play limits apply independently.

## Transcode between charsets

```sh
cube text transcode --from utf8 --to iso8859_1 --text 'é' --output latin1.bin
```

The new file contains a single byte `e9`. The source literal contains two UTF-8
bytes, `c3a9`. The supported names are `ascii`, `utf8`, `utf16_le`, `utf16_be`,
`utf32_le`, `utf32_be`, `iso8859_1` and `windows1252`. Use a file or stdin for
exact bytes in a non-UTF-8 source. Endianness is fixed by the selected name.

For Unicode encodings, `--source-bom` can preserve the initial scalar, strip
one matching signature, require and strip one, or forbid one. Preserve is the
default. The other policies reject an opposite-endian signature. Use
`--target-bom emit` to add one target signature. The default is `omit`. A
preserved leading U+FEFF remains a scalar even when a target signature is
emitted.

ISO-8859-1 maps byte values directly to the corresponding Unicode scalars,
including C1 controls. Windows-1252 follows Microsoft mapping 2.01
(1998-04-15). Its undefined bytes are `81`, `8d`, `8f`, `90`, and `9d` hex.
Both the decoder and encoder fail strictly by default.
[ISO/IEC 8859-1 mapping 2.0](https://www.unicode.org/Public/MAPPINGS/ISO8859/8859-1.TXT), [Microsoft CP1252 table](https://www.unicode.org/Public/MAPPINGS/VENDORS/MICSFT/WINDOWS/CP1252.TXT)

Choose `--decode-errors replace` to substitute U+FFFD per malformed source
subpart. Choose `--encode-errors replace` to write `?` for a scalar unavailable
in a single-byte target. Each stage also supports `ignore` to discard that
subpart or scalar. These decisions are independent and can both record a
loss at the same source position. Diagnostics retain up to 256 events with
original byte and scalar offsets, total losses and a truncation flag. The
input limit is 1 MiB and the output limit is 4 MiB, including any emitted
signature. No settings fold characters, replace newlines or perform best-fit
conversion. [Unicode 17.0 scalar and malformed-subpart rules](https://www.unicode.org/versions/Unicode17.0.0/core-spec/chapter-3/)

## Use the same operations in APIs

Representation conversion has four named operations under
`encoding.representation`. Select `bytes_to_bytes`, `bytes_to_text`,
`text_to_bytes` or `text_to_text` to match the raw and textual ports. Use
`text.charset.transcode` with byte ports on both sides. The operations expose an
`output` value and a separate `report` through direct SDK and Play execution.
For recipes using one fixed format, the individual bounded codecs remain
available through their existing pipeline adapters.
