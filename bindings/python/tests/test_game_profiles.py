"""Exercise exact values from the installed native game SDK."""

import json
import math
from pathlib import Path

import cube
import pytest

ROOT = Path(__file__).resolve().parents[3]
CASES = json.loads(
    (ROOT / "crates/cube-core/src/games/fixtures.json").read_text(encoding="utf-8")
)


@pytest.mark.parametrize("operation,case", CASES.items())
def test_every_game_profile_executes_with_exact_outputs(operation, case):
    assert (
        cube.execute_game_profile(operation, case["inputs"], case["parameters"])
        == case["outputs"]
    )


def test_native_nonogram_returns_builtin_exact_integers():
    line = {"cells": ["unknown"] * 128, "clues": [1] * 20}
    count = cube.execute_game_profile("game.nonogram.line", {"line": line}, {})[
        "report"
    ]["solution_count"]
    assert type(count) is int
    assert count == math.comb(109, 20)


def test_game_errors_keep_codes_and_hide_supplied_text():
    with pytest.raises(ValueError) as failure:
        cube.execute_game_profile("game.chess.pgn.parse", {"input": "1. Nh9 *"}, {})
    assert failure.value.code == "invalid_input"
    assert "Nh9" not in str(failure.value)
