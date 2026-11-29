"""Execute every legacy case through its installed native Python byte transport."""

import base64
import json
from pathlib import Path

import cube
import pytest

ROOT = Path(__file__).resolve().parents[3]
CASES = json.loads(
    (ROOT / "crates/cube-core/src/legacy/fixtures.json").read_text(encoding="utf-8")
)


def native_ports(ports):
    return {
        name: base64.b64decode(value["base64"])
        if isinstance(value, dict) and value.keys() == {"base64"}
        else value
        for name, value in ports.items()
    }


@pytest.mark.parametrize("operation,case", CASES.items())
def test_every_legacy_profile_executes_through_native_ports(operation, case):
    result = cube.execute_legacy_profile(
        operation, native_ports(case["inputs"]), case["parameters"]
    )
    assert result == native_ports(case["outputs"])


def test_code_page_text_limits_count_native_bytes_instead_of_json_escaping():
    encode = cube.execute_legacy_profile
    text = "\x00" * (1 << 20)
    options = {"profile": "cp437"}
    assert encode("encoding.code_page.encode", {"input": text}, options)["output"] == (
        b"\x00" * len(text)
    )
    with pytest.raises(ValueError):
        encode("encoding.code_page.encode", {"input": text + "x"}, options)
