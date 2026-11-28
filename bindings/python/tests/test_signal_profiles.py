"""Run every signal profile through the installed native extension."""

import base64
import json
from pathlib import Path

import cube
import pytest

ROOT = Path(__file__).resolve().parents[3]
CASES = json.loads(
    (ROOT / "crates/cube-core/src/media/signal/fixtures.json").read_text(
        encoding="utf-8"
    )
)


def port(value):
    if isinstance(value, dict) and value.keys() == {"base64"}:
        return base64.b64decode(value["base64"])
    return value


@pytest.mark.parametrize("operation,case", CASES.items())
def test_every_signal_profile_executes_through_native_ports(operation, case):
    inputs = {name: port(value) for name, value in case["inputs"].items()}
    actual = cube.execute_signal_profile(operation, inputs, case["parameters"])
    assert actual.keys() == case["outputs"].keys()
    for name, expected in case["outputs"].items():
        value = actual[name]
        if name == "image":
            assert isinstance(value, cube.Image)
            assert value.width == expected["width"]
            assert value.height == expected["height"]
            assert value.info()["color_model"] == expected["color_model"]
            assert value.samples == port(expected["samples"])
        else:
            assert value == port(expected)


def test_signal_profiles_accept_native_bytes_in_pcm_and_smf_records():
    execute = cube.execute_signal_profile
    pcm = {
        "data": b"\x80\xc0",
        "channels": [0],
        "frames": 2,
        "start_frame": 7,
        "format": {
            "format_tag": 1,
            "channels": 1,
            "sample_rate": 8000,
            "bits_per_sample": 8,
            "block_align": 1,
            "byte_rate": 8000,
        },
    }
    export = {"bits_per_sample": 8, "quantization": "nearest_even", "clip": "error"}
    result = execute(
        "audio.signal.phase_invert", {"input": {"pcm": pcm}}, {"export": export}
    )
    assert result["pcm"] == b"\x80\x40"
    assert result["output"]["audio"]["start_frame"] == 7
    assert isinstance(pcm["data"], bytes)
    midi = port(CASES["midi.smf.parse"]["inputs"]["input"])
    result = execute(
        "midi.time.convert",
        {
            "input": {
                "source": {"smf": midi},
                "queries": [{"kind": "tick", "tick": 480}],
            }
        },
        {},
    )
    assert result["output"]["answers"][0]["microseconds"] == {
        "numerator": "500000",
        "denominator": "1",
    }
