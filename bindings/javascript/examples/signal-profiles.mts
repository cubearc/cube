import { createCube } from '@cubearc/cube';

const cube = await createCube();
const { output: spectrum } = cube.execute({
  operation: 'audio.signal.fft',
  version: 1,
  inputs: { input: { real: [1, 0, 0, 0] } },
  parameters: { direction: 'forward', sample_rate: 8 },
});
console.log(spectrum.frequencies_hz, spectrum.values);

const { output: encoded } = cube.execute({
  operation: 'midi.vlq.encode',
  version: 1,
  inputs: { input: 480 },
});
const { output: decoded } = cube.execute({
  operation: 'midi.vlq.decode',
  version: 1,
  inputs: { input: encoded },
});
if (decoded.value !== 480 || decoded.consumed !== 2) {
  throw new Error('Unexpected MIDI variable-length quantity');
}
