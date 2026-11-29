"""Execute every protocol case through its installed native Python byte transport."""

import base64
import json
from pathlib import Path

import cube
import pytest

ROOT = Path(__file__).resolve().parents[3]
CASES = json.loads(
    (ROOT / "crates/cube-core/src/protocol/fixtures.json").read_text(encoding="utf-8")
)


def native_ports(ports):
    return {
        name: base64.b64decode(value["base64"])
        if isinstance(value, dict) and value.keys() == {"base64"}
        else value
        for name, value in ports.items()
    }


@pytest.mark.parametrize("operation,case", CASES.items())
def test_every_protocol_profile_executes_through_native_ports(operation, case):
    result = cube.execute_protocol_profile(
        operation, native_ports(case["inputs"]), case["parameters"]
    )
    assert result == native_ports(case["outputs"])


def test_native_protocol_transfer_size_and_exact_unix_counts():
    execute = cube.execute_protocol_profile
    raw = bytes(1 << 20)
    wire = execute("encoding.mime_base64.encode", {"input": raw}, {})["output"]
    assert len(wire) > len(raw)
    assert wire.startswith(b"A" * 76 + b"\r\n")
    with pytest.raises(ValueError):
        execute("encoding.mime_base64.encode", {"input": raw + b"x"}, {})

    reports = execute(
        "text.timestamp.from_unix",
        {"items": [-(1 << 63)]},
        {"unit": "nanoseconds"},
    )["reports"]
    assert reports[0]["canonical"] == "1677-09-21T00:12:43.145224192Z"
