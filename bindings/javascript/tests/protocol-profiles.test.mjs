import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import test from 'node:test';

import { createCube } from '../dist/node.mjs';

const cube = await createCube();
const cases = JSON.parse(await readFile(new URL(
  '../../../crates/cube-core/src/protocol/fixtures.json', import.meta.url), 'utf8'));

function ports(wire) {
  return Object.fromEntries(Object.entries(wire).map(([name, value]) => [
    name, value && typeof value === 'object' && Object.keys(value).length === 1 &&
      typeof value.base64 === 'string' ? Uint8Array.from(Buffer.from(value.base64, 'base64')) : value,
  ]));
}

test('protocol profiles execute through explicit JS byte and structured ports', () => {
  for (const [operation, { inputs, parameters, outputs }] of Object.entries(cases)) {
    assert.deepEqual(cube.execute({ operation, version: 1, inputs: ports(inputs), parameters }),
      ports(outputs), operation);
  }
});

test('protocol transfer accepts the raw byte limit and larger encoded output', () => {
  const encode = input => cube.execute({
    operation: 'encoding.mime_base64.encode', version: 1, inputs: { input },
  }).output;
  const payload = new Uint8Array(1 << 20);
  const encoded = encode(payload);
  assert.ok(encoded.length > payload.length);
  assert.equal(Buffer.from(encoded.subarray(0, 78)).toString(), 'A'.repeat(76) + '\r\n');
  assert.throws(() => encode(new Uint8Array((1 << 20) + 1)), { code: 'resource_limit' });
});
