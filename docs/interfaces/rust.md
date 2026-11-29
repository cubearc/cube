# Rust interface

Core operations live in `crates/cube-core`. With a trusted Cube checkout, add a
path dependency from your application's Cargo manifest:

```toml
[dependencies]
cube-core = { path = "../cube/crates/cube-core" }
```

Adjust that path to your actual checkout. The shared workspace currently uses
edition 2024. No published crates.io package is assumed.

From Cube's repository root, build the full public API reference:

```sh
cargo doc -p cube-core --no-deps --open
```

Rustdoc owns public signatures, types and their examples. Use the
[operation reference](../reference/operations.md) for cross-interface contracts,
and [Contributing](../../CONTRIBUTING.md) for extension and verification.

## Offline protocols

The `cube_core::protocol` module exposes byte framing, transfer encodings,
web parsing, timestamps, identifiers and GSM/SMS using regular Rust types.
See [offline protocols](../reference/topics/offline-protocols.md) for the
selected specifications and wire representations.

## Game profiles

The `cube_core::games` modules expose standard chess notation and legal moves,
grid validation, nonogram lines and card shuffles using concrete Rust types.
[Game formats and combinatorial operations](../reference/topics/game-formats.md)

## Convert representations and charsets

Use `cube_core::encoding::conversion::convert` for an exact byte boundary or
`cube_core::text::transcode::transcode` to preserve Unicode scalars. Both APIs
return the payload and a separate typed report.

```rust
use cube_core::encoding::conversion::{Format, Input, Options, convert};

let result = convert(Input::Text("AP8="), Options::new(Format::Base64, Format::Hex))?;
assert_eq!(result.output.as_bytes(), b"00ff");
assert_eq!(result.report.decoded_bytes, 2);
```

[Representation and charset rules](../reference/topics/representation-conversion.md)
