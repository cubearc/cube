"""Exercise exact conversion and loss evidence through the installed SDK."""

import base64
import json
from pathlib import Path

import cube
import pytest

ROOT = Path(__file__).resolve().parents[3]
CASES = json.loads(
    (ROOT / "crates/cube-core/src/encoding/conversion/fixtures.json").read_text(
        encoding="utf-8"
    )
)


def native(value):
    return base64.b64decode(value["base64"]) if isinstance(value, dict) else value


@pytest.mark.parametrize("operation,case", CASES.items())
def test_all_conversion_ports_use_native_value_types(operation, case):
    actual = cube.execute_conversion(
        operation,
        {"input": native(case["inputs"]["input"])},
        case["parameters"],
    )
    assert actual == {
        "output": native(case["outputs"]["output"]),
        "report": case["outputs"]["report"],
    }


def test_transcoding_raw_output_at_exact_limit():
    result = cube.execute_conversion(
        "text.charset.transcode",
        {"input": b"A" * (1 << 20)},
        {"from": "ascii", "to": "utf32_be"},
    )
    assert result["output"] == b"\0\0\0A" * (1 << 20)
    assert result["report"]["lossy"] is False
    with pytest.raises(ValueError) as failure:
        cube.execute_conversion(
            "text.charset.transcode",
            {"input": b"A" * (1 << 20)},
            {"from": "ascii", "to": "utf32_be", "target_bom": "emit"},
        )
    assert failure.value.code == "resource_limit"


def test_offset_in_original_transport_and_explicit_false():
    with pytest.raises(ValueError) as failure:
        cube.execute_conversion(
            "encoding.representation.text_to_bytes",
            {"input": " \t0xGG"},
            {
                "from": "hex",
                "to": "raw",
                "preset": "relaxed",
                "source": {"allow_hex_prefix": True},
            },
        )
    assert failure.value.code == "invalid_input"
    assert failure.value.offset == 4
    assert "GG" not in str(failure.value)
    with pytest.raises(ValueError):
        cube.execute_conversion(
            "encoding.representation.text_to_bytes",
            {"input": "mY"},
            {
                "from": "base32",
                "to": "raw",
                "preset": "relaxed",
                "source": {"lowercase_base32": False},
            },
        )
