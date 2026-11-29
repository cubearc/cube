import { createCube } from '@cubearc/cube';

const cube = await createCube();
const { report, payload } = cube.execute({
  operation: 'file.load_segments.inspect',
  version: 1,
  inputs: { input: Uint8Array.of(0x01, 0x08, 0x41) },
  parameters: { profile: 'c64_prg', retain_payload: true },
});
if (report.segments[0]?.start !== 2049 || payload?.[0] !== 0x41) {
  throw new Error('Unexpected C64 load segment');
}
