import { createCube } from '@cubearc/cube';

const cube = await createCube();
const { output } = cube.execute({
  operation: 'binary.cobs.encode',
  version: 1,
  inputs: { input: Uint8Array.of(0x11, 0, 0x22) },
  parameters: { delimited: true },
});
const wire: Uint8Array = output;
if (wire.join(',') !== '2,17,2,34,0') {
  throw new Error('Unexpected COBS frame');
}

const { reports } = cube.execute({
  operation: 'text.timestamp.from_unix',
  version: 1,
  inputs: { items: ['-9223372036854775808'] },
  parameters: { unit: 'nanoseconds' },
});
if (reports[0]?.canonical !== '1677-09-21T00:12:43.145224192Z') {
  throw new Error('Unexpected Unix timestamp');
}
