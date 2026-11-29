import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import test from 'node:test';

import { createCube } from '../dist/node.mjs';

const cube = await createCube();
const cases = JSON.parse(await readFile(new URL(
  '../../../crates/cube-core/src/legacy/fixtures.json', import.meta.url), 'utf8'));

function ports(wire) {
  return Object.fromEntries(Object.entries(wire).map(([name, value]) => [
    name, value && typeof value === 'object' && Object.keys(value).length === 1 &&
      typeof value.base64 === 'string' ? Uint8Array.from(Buffer.from(value.base64, 'base64')) : value,
  ]));
}

test('historical formats execute through explicit JS byte and structured ports', () => {
  for (const [operation, { inputs, parameters, outputs }] of Object.entries(cases)) {
    assert.deepEqual(cube.execute({ operation, version: 1, inputs: ports(inputs), parameters }),
      ports(outputs), operation);
  }
});

test('historical disk transport admits 32 MiB and rejects one byte more', () => {
  const disk = new Uint8Array(32 << 20);
  const bpb = new DataView(disk.buffer);
  for (const [offset, value] of [[11, 4096], [19, 8192], [24, 32], [26, 2]]) {
    bpb.setUint16(offset, value, true);
  }
  const inspect = input => cube.execute({
    operation: 'file.atari_st.inspect', version: 1, inputs: { input },
    parameters: { tracks: 128, sides: 2, sectors_per_track: 32, bytes_per_sector: 4096, sector: 8191 },
  });
  const { report, sector } = inspect(disk);
  assert.equal(report.sectors, 8192);
  assert.deepEqual(report.selected, { offset: (32 << 20) - 4096, length: 4096 });
  assert.equal(sector.length, 4096);
  assert.throws(() => inspect(new Uint8Array((32 << 20) + 1)), { code: 'resource_limit' });
});
