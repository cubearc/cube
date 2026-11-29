# Python SDK

Use Cube from Python scripts and applications. The native SDK calls the Rust
engine directly, without starting a CLI process. It supports the operations in
the [operation reference](../reference/operations.md).

[Install the SDK](../installation.md#python), then import `cube`.

## Bytes and text

```python
import cube

decoded = cube.base64_decode("SGVsbG8=")
print(decoded)
# b'Hello'
print(cube.utf8_decode(decoded))
# Hello
```

Use `bytes` for binary data and `str` for text. Binary results are returned as bytes,
without the CLI's hexadecimal display or an added newline.
See [bytes and text](../concepts/data.md) for the data model.

## Text profiles

Pass an explicit request dictionary to a native text operation.

```python
import cube

report = cube.text_select_words({"text": "café azul", "indices": [-1, 1]})
print([item["text"] for item in report["selected"]])
# ['azul', 'café']
```

Each result includes its original UTF-8 byte and scalar spans.
See [Unicode text profiles](../reference/topics/unicode-text-profiles.md)
for request fields and [phonetic profiles](../reference/topics/phonetic-text-profiles.md)
for name-key operations.

## Exact numeric reports

Pass a request dictionary to `cube.number_<name>`. Exact large numeric
results use Python's builtin `int`, including rational numerators and
denominators.

```python
import cube

maximum = (1 << 128) - 1
code = cube.number_gray({"direction": "encode", "width": 128, "value": maximum})
assert code["value"] == 1 << 127
```

See [exact numerics and statistical analysis](../reference/topics/numeric-analysis.md)
for request fields and bounds.

## Run a bounded formal search

Pass explicit request dictionaries to the graph, CNF, exact cover and term
analysis functions. The optional `cancel` keyword on cooperative searches
takes a `cube.CancellationToken`. Use result status and completion fields to
distinguish a finished proof from an interrupted search.

```python
import cube

formula = {"variables": [1], "clauses": [[1], [-1]]}
report = cube.logic_cdcl({"action": "solve", "formula": formula, "proof": True})
assert report["result"] == {"status": "unsat", "proof": [[]]}
```

See [formal computation operations](../reference/topics/formal-analysis.md).

## Work with images in memory

You can create an image from a byte buffer and inspect it without a temporary file:

```python
import cube

image = cube.Image.from_samples(2, 1, "rgb", b"\xff\x00\x00\x00\x00\xff")
rotated = image.rotate(90)
print(rotated.width, rotated.height)
# 1 2
```

The original image stays 2 × 1; rotation returns a new image. Use `Image.open(path)` to read a file and
`image.save_png(path)` to save one.

## Transform signals and read MIDI

`cube.execute_signal_profile(operation, inputs, parameters)` accepts native
`bytes` for named binary ports, including Standard MIDI File and SSTV PCM
inputs. PCM `data` and tempo-source `smf` fields also accept `bytes`.
Use `cube.Image` to inspect or save the optional SSTV image.

```python
import cube

encoded = cube.execute_signal_profile("midi.vlq.encode", {"input": 480}, {})["output"]
assert encoded == bytes([0x83, 0x60])
report = cube.execute_signal_profile("midi.vlq.decode", {"input": encoded}, {})["output"]
assert report == {"value": 480, "consumed": 2}
```

[Signal and MIDI profiles](../reference/topics/audio-analysis.md).

## Compose operations

Pipelines can pass typed values between supported operations and retain selected
intermediate results:

```python
import cube

steps = [
    {"operation": "encoding.hex.encode", "version": 1},
    {"operation": "encoding.hex.decode", "version": 1},
]
result = cube.execute_pipeline(steps, b"\x00\xff", capture=[0])
print(result["output"])
# b'\x00\xff'
print(result["intermediates"])
# {0: '00ff'}
```

Direct API support does not imply pipeline support. Use `cube.pipeline_adapters()`
to list compatible operations. See [pipeline rules](../reference/topics/compose-operations.md)
for types, versions and limits.

## Read and write files

File APIs accept strings or `Path` objects and require authorized regular files;
they reject symbolic links. Cube extraction and image-save methods create new
files and reject existing destinations.

Ordinary Python file writes follow Python's own rules. For example,
`Path.write_bytes(...)` overwrites an existing file. Choose the destination
deliberately when saving returned bytes.

## Rank classical candidates

Supply a model and an explicit key list to keep the experiment reproducible:

```python
import cube

model = {
    "kind": "dictionary",
    "entries": [{"text": "A", "weight": 1}],
    "unseen_weight": 0,
}
report = cube.caesar_rank({"text": "B", "shifts": [0, 1], "model": model})
print(report["candidates"][0]["plaintext"], report["status"]["complete"])
# A True
```

The score reflects this caller model; it is not a probability of correctness.
Reports retain key aliases and completion status. Python keeps fixed-point scores
as exact integers. The optional `cancellation=` keyword accepts the existing
`cube.CancellationToken`; analysis releases the GIL so another thread can cancel.
See [classical cryptanalysis](../reference/topics/cryptanalysis.md) for model
semantics, period evidence, transposition search, token observations and crib checks.
For already counted symbols, `cube.frequency_compare` accepts aligned bins and
an explicit expectation policy:

```python
report = cube.frequency_compare({
    "bins": [
        {"label": "A", "observed": 20, "expected": 25},
        {"label": "B", "observed": 30, "expected": 25},
        {"label": "C", "observed": 50, "expected": 50},
    ],
    "expected_policy": "counts",
})
print(report["distance"])
# {'kind': 'finite', 'value': 2.0}
```

This is a frequency distance, not a probability of correctness.

## Discover operations

```python
import cube

description = cube.describe_operation("encoding.base64.decode", include_metadata=True)
print(description["metadata"]["python_api"])
# base64_decode
```

`cube.operations()` lists the installed operations. Where available, optional
metadata identifies the Python entry point. The [Python API signatures](../../bindings/python/python/cube/_native.pyi)
list functions, classes, arguments and return types. Use the
[operation reference](../reference/operations.md) for formats and limits.

## Limits and report completeness

Core limits apply in addition to Python transport checks. Read
[resource budgets](../concepts/resource-limits.md) and
[complete and partial results](../concepts/results.md) before interpreting a
resource stop; the operation reference defines its fields and failure policy.

## AES key wrapping

`cube.aes_key_wrap(data, parameters_json)` and
`cube.aes_key_unwrap(data, parameters_json)` use explicit RFC3394/5649 profiles.
Unwrap returns bytes only after complete integrity verification. See
[AES key wrapping](../reference/topics/key-wrapping.md) for private settings,
lengths, failure behavior and limits.

## Authenticated byte encryption

`cube.aead_encrypt(data, associated_data, parameters_json)` returns a
`(ciphertext, tag)` pair. `cube.aead_decrypt(data, associated_data, tag,
parameters_json)` returns bytes only after complete verification.
Nonce-free `aes_siv_encrypt` and `aes_siv_decrypt` accept `list[bytes]` for ordered
associated-data components. See [authenticated byte encryption](../reference/topics/authenticated-ciphers.md)
for exact profiles, private settings and limits.

## AES byte modes

`cube.aes_mode_encrypt(data, parameters_json)` and
`cube.aes_mode_decrypt(data, parameters_json)` execute explicit ECB/CBC/CFB128/OFB/CTR
profiles through Core. See [AES byte modes](../reference/topics/aes-modes.md)
for required private settings, padding, IV rules and limits.

## Raw AES blocks

For raw AES interoperability, `cube.aes_encrypt_blocks(data, key)` and
`cube.aes_decrypt_blocks(data, key)` accept and return `bytes`; the key contains
16, 24 or 32 bytes. They do not authenticate data or define an encrypted message
format. Caller-owned Python key/input/output objects remain in Python memory.
See [raw AES blocks](../reference/topics/aes-blocks.md) for bounds and semantics.

## Errors

```python
import cube

try:
    cube.hex_decode("zz")
except ValueError as error:
    print(error.code, error.operation)
# invalid_input encoding.hex.decode
```

Operation validation errors use `ValueError` with `code`, `operation`, `parameter`
and `offset` attributes where available. Pipeline errors add `step` context.
File I/O failures use `OSError`.

Incorrect argument types raise `TypeError`; values outside a binding's numeric
range raise `OverflowError`, such as a Caesar shift outside the signed 32-bit range.
Those argument errors may have no operation-context attributes.

<a id="python-interface"></a>

## Continue an Enigma message

For historical machine messages, `cube.enigma(text, parameters)` returns a dict
with `text`, `final_windows` and `trace`. To process consecutive in-memory chunks,
replace `parameters["windows"]` with the preceding `final_windows`; keep all
other settings. Reset to the original windows for reciprocal decoding. See
[Enigma settings and limits](../reference/topics/enigma.md).

`cube.wheatstone_encode`, `cube.kryha_encode` and `cube.alberti_encode`
(and their `_decode` counterparts) accept text and a settings dictionary. Their
reports contain `text`, `trace` and a continuation state. Use the returned
`final_state` as the next settings' `initial_state`; Alberti instead uses
`final_index` and `initial_index`. See [clock and shifting disks](../reference/topics/stateful-disks.md)
for exact profiles, prepared alphabets and limits.

`cube.lorenz_encode(codes, settings)` and `cube.lorenz_decode(codes, settings)`
use unpacked integers 0–31 and return `codes`, `final_state` and `trace`. The
settings require complete wheel pins and delayed history, including the KT
switch. See [Lorenz five-bit streams](../reference/topics/lorenz.md).

## Hagelin pin-and-lug profiles

`cube.hagelin_encode(text, settings)` and `cube.hagelin_decode(text, settings)`
accept a complete required C-36, C-38, M-209, C-52 C2 or later CX-52M-27
configuration and prepared uppercase text. They return `text`, `final_state`
and optional `trace`. Reuse the returned logical contact indices as
`initial_state` for continuation. See [Hagelin pin-and-lug profiles](../reference/topics/hagelin.md)
for precise hardware variants and independent Core/transport limits.

## Siemens T52a/b streams

`cube.t52ab_encode(codes, settings)` and `cube.t52ab_decode(codes, settings)`
use explicit fixed cam facts, wheel assignments and the actual pluggable
switch network. Codes are unpacked integers 0–31. Results include `codes`,
`final_state` and optional `trace`; decoding inverts permutation before XOR.
See [Siemens T52a/b streams](../reference/topics/t52ab.md) for contact phase,
configuration and host limits.

## Swiss NEMA Model45

`cube.nema_encode(text, settings)` and `cube.nema_decode(text, settings)` use
explicit operational/training wheel selections and ten physical lower-row
windows. Results include `text`, `final_state.windows` and optional trace.
See [Swiss NEMA Model45](../reference/topics/nema.md) for the complete source
example, timing, window convention and chunk continuation.

## Typex Mark22

`cube.typex_encode(text, settings)` and `cube.typex_decode(text, settings)` run
[configured Typex Mark22](../reference/topics/typex.md) through native Core.
Supply complete wiring and physical state; returned `final_state` resumes the
next block. The operation accepts prepared A–Z contact symbols without automatic
keyboard shifts or an inferred historical key.

## SIGABA and KL7

`cube.sigaba_encode(text, settings)` and `cube.sigaba_decode(text, settings)` run
[SIGABA CSP889](../reference/topics/sigaba.md). `cube.kl7_encode(text, settings)`
and `cube.kl7_decode(text, settings)` run [KL7](../reference/topics/kl7.md).
All four functions use native Core with complete named-profile settings and
return `final_state` for continuation. Input is prepared A–Z contact labels,
without automatic keyboard shifts or message-key preparation.

`cube.fialka_encode(codes, settings)` and `cube.fialka_decode(codes, settings)`
run the [Fialka M-125 thirty-contact mechanism](../reference/topics/fialka.md).
`cube.red_encode(text, settings)` / `cube.red_decode(text, settings)` and
`cube.purple_encode(text, settings)` / `cube.purple_decode(text, settings)` run
[RED Type A](../reference/topics/red.md) and [PURPLE Type B](../reference/topics/purple.md).
All use native Core, explicit key/state dictionaries and returned `final_state`
for continuation. Fialka uses integer contacts 0–29; RED and PURPLE use prepared
uppercase A–Z. Their references define exact profiles and independent limits.

## Raw stream transforms

Use `cube.stream_transform(profile, data, key, nonce, counter)` for explicit
ChaCha/Salsa interoperability and `cube.vernam(data, pad)` for educational
exact-pad XOR. Inputs and results are bytes. See [profiles and limits](../reference/topics/stream-ciphers.md)
for required nonce/counter sizes, privacy and backend qualification.

### Exact numeral-string FPE

`fpe_encrypt(digits, parameters_json)` and `fpe_decrypt` use required numeric
radix, exact key/tweak and profile settings. See [FPE profiles](../reference/topics/format-preserving-encryption.md) for historical status, domain limits and the published example.

### OpenSSL legacy files

`openssl_decrypt(data, parameters_json)` requires an exact cipher/KDF/salt profile
and password bytes; its result is unauthenticated. See [OpenSSL legacy files](../reference/topics/openssl-legacy.md) for the compatibility matrix and private settings example.

### Authenticated age files

`age_decrypt(data, parameters_json)` accepts the exact binaryv1/X25519 profile and
one private caller identity. It returns bytes after complete authentication only.
See [age files](../reference/topics/age-files.md) for boundaries and the published test identity example.


## Historical profiles

`execute_legacy_profile` takes an operation ID, named inputs and named
parameters. Byte ports accept and return native `bytes`.

```python
from cube import execute_legacy_profile

result = execute_legacy_profile(
    "file.load_segments.inspect",
    {"input": b"\x01\x08A"},
    {"profile": "c64_prg", "retain_payload": True},
)
assert result["report"]["segments"][0]["start"] == 2049
assert result["payload"] == b"A"
```

See [historical encodings and media](../reference/topics/legacy-media.md).

## Offline protocols

Use `execute_protocol_profile(operation, inputs, parameters)` with Python
`bytes` for top-level byte ports and ordinary containers for records. See the
[offline protocols reference](../reference/topics/offline-protocols.md) for
examples, batch encodings and exact Unix counts.

## Game profiles

Use `execute_game_profile(operation, inputs, parameters)` with named Python
containers. Reported nonogram counts use built-in integers at every supported
precision. [Game formats and combinatorial operations](../reference/topics/game-formats.md)

## Convert representations and charsets

Call `execute_conversion` with the operation ID, named inputs, and explicit settings. Byte ports use Python `bytes`, and text ports use `str`.

```python
from cube import execute_conversion

result = execute_conversion(
    "text.charset.transcode",
    {"input": "é".encode("utf-8")},
    {"from": "utf8", "to": "iso8859_1"},
)
assert result["output"] == bytes.fromhex("e9")
```

[Representation and charset rules](../reference/topics/representation-conversion.md)
