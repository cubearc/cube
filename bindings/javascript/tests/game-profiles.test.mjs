import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import test from 'node:test';

import { createCube } from '../dist/node.mjs';

const cube = await createCube();
const cases = JSON.parse(await readFile(new URL(
  '../../../crates/cube-core/src/games/fixtures.json', import.meta.url), 'utf8'));

test('every game profile returns its exact named result in Wasm', () => {
  for (const [operation, {inputs, parameters, outputs}] of Object.entries(cases)) {
    assert.deepEqual(cube.execute({operation, version: 1, inputs, parameters}), outputs, operation);
  }
});

test('nonogram uses decimal strings beyond the safe Number range', () => {
  let expected = 1n;
  for (let i = 1n; i <= 20n; ++i) expected = expected * (89n + i) / i;
  const {report} = cube.execute({
    operation: 'game.nonogram.line', version: 1,
    inputs: {line: {cells: Array(128).fill('unknown'), clues: Array(20).fill(1)}},
  });
  assert.equal(report.solution_count, String(expected));
});

test('game input limits reject malformed and oversized requests', () => {
  const run = input => cube.execute({
    operation: 'game.chess.pgn.parse', version: 1, inputs: {input},
  });
  assert.throws(() => run('1. Nh9 *'), {code: 'invalid_input'});
  assert.throws(() => run(' '.repeat((1 << 20) + 1)), {code: 'resource_limit'});
});
