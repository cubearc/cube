import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import test from 'node:test';

import { createCube } from '../dist/node.mjs';

const cube = await createCube();
const cases = JSON.parse(await readFile(new URL(
  '../../../crates/cube-core/src/encoding/conversion/fixtures.json', import.meta.url), 'utf8'));
const value = input => typeof input === 'string' ? input
  : Uint8Array.from(Buffer.from(input.base64, 'base64'));

test('all converter and charset operations execute exact fixtures in Wasm', () => {
  for (const [operation, row] of Object.entries(cases)) {
    const result = cube.execute({operation, version: 1, inputs: {input: value(row.inputs.input)}, parameters: row.parameters});
    assert.deepEqual(result, {output: value(row.outputs.output), report: row.outputs.report}, operation);
  }
});

test('Wasm returns raw UTF-32 bytes beyond the standard transport ceiling', () => {
  const {output} = cube.execute({
    operation: 'text.charset.transcode', version: 1,
    parameters: {from: 'ascii', to: 'utf32_be'},
    inputs: {input: new Uint8Array(1 << 20).fill(65)},
  });
  assert.equal(output.length, 4 << 20);
  assert.deepEqual(output.subarray(0, 8), Uint8Array.of(0, 0, 0, 65, 0, 0, 0, 65));
  assert.deepEqual(output.subarray(-4), Uint8Array.of(0, 0, 0, 65));
});

test('format choices and original source error offsets survive SDK transport', () => {
  const run = (input, parameters) => cube.execute({
    operation: 'encoding.representation.text_to_bytes', version: 1, inputs: {input}, parameters,
  });
  assert.throws(() => run(' \t0xGG', {from: 'hex', to: 'raw', preset: 'relaxed', source: {allow_hex_prefix: true}}),
    {code: 'invalid_input', offset: 4});
  assert.throws(() => run('mY', {from: 'base32', to: 'raw', preset: 'relaxed', source: {lowercase_base32: false}}),
    {code: 'invalid_input'});
  assert.throws(() => run('A', {from: 'ascii', to: 'hex'}), {code: 'invalid_parameter'});
});
