import assert from 'node:assert/strict';
import test from 'node:test';
import { createCube } from '../dist/node.mjs';

const cube = await createCube();
const rate = 8000;
const pi2 = 2 * Math.PI;
const color = level => 1500 + 800 * level / 255;

function recording(mode, vis, prefix, sampleRate = rate) {
  const periods = {robot36: 150000, martin_m1: 446446, scottie_s1: 428220};
  const lines = mode === 'robot36' ? 240 : 256;
  const extra = mode === 'scottie_s1' ? 9000 : 0;
  const at = us => prefix + Math.floor(us * sampleRate / 1e6);
  const pcm = new Uint8Array(2 * at(910000 + extra + lines * periods[mode]));
  const samples = new DataView(pcm.buffer);
  function tone(time, duration, hz) {
    const start = at(time);
    for (let i = start; i < at(time + duration); i++) {
      samples.setInt16(2 * i, Math.round(23500 * Math.cos(pi2 * hz * (i - start) / sampleRate + 0.23)), true);
    }
  }
  tone(0, 300000, 1900);
  tone(300000, 10000, 1200);
  tone(310000, 300000, 1900);
  tone(610000, 30000, 1200);
  const parity = [...vis.toString(2)].filter(bit => bit === '1').length % 2;
  for (let bit = 0; bit < 8; bit++) {
    tone(640000 + 30000 * bit, 30000, (bit === 7 ? parity : (vis >> bit) & 1) ? 1100 : 1300);
  }
  tone(880000, 30000, 1200);
  if (extra) tone(910000, extra, 1200);
  for (let row = 0; row < lines; row++) {
    const start = 910000 + extra + periods[mode] * row;
    const upper = row < lines / 2;
    if (mode === 'robot36') {
      tone(start, 9000, 1200);
      tone(start + 12000, 88000, color(upper ? 126 : 164));
      tone(start + 100000, 4500, row % 2 ? 2300 : 1500);
      tone(start + 106000, 44000, color(row % 2 ? 96 : 160));
    } else if (mode === 'martin_m1') {
      tone(start, 4862, 1200);
      tone(start + 5434, 146432, color(upper ? 64 : 224));
      tone(start + 152438, 146432, color(upper ? 128 : 24));
      tone(start + 299442, 146432, color(upper ? 192 : 96));
    } else {
      tone(start + 1500, 138240, color(upper ? 64 : 224));
      tone(start + 141240, 138240, color(upper ? 128 : 24));
      tone(start + 279480, 9000, 1200);
      tone(start + 289980, 138240, color(upper ? 192 : 96));
    }
  }
  return pcm;
}

for (const [mode, vis, lines, sampleRate, firstBand, secondBand] of [
  ['robot36', 8, 240, rate, [179, 115, 64], [223, 159, 108]],
  ['martin_m1', 44, 256, 48000, [192, 64, 128], [96, 224, 24]],
  ['scottie_s1', 60, 256, rate, [192, 64, 128], [96, 224, 24]],
]) {
  test(`compiled SDK decodes a full ${mode} recording with VIS and absolute sample positions`, () => {
    const prefix = 31;
    const input = recording(mode, vis, prefix, sampleRate);
    const options = {mode, sample_rate: sampleRate, start_sample: prefix};
    const execute = pcm => cube.execute({operation: 'audio.signal.sstv', version: 1, inputs: {input: pcm}, parameters: options});
    const frame = execute(input);
    assert.equal(frame.output.status, 'decoded');
    assert.equal(frame.output.vis, vis);
    assert.equal(frame.output.end_sample, input.length / 2);
    assert.equal(frame.image.width, 320);
    assert.equal(frame.image.height, lines);
    assert.equal(frame.output.lines.length, lines);
    assert.ok(frame.output.lines.every(line => line.sync && line.uncertain_components === 0));
    const pixels = Buffer.from(frame.image.samples.base64, 'base64');
    assert.equal(pixels.length, 320 * lines * 3);
    const half = pixels.length / 2;
    assert.deepEqual(pixels.subarray(0, half), Buffer.alloc(half, Buffer.from(firstBand)));
    assert.deepEqual(pixels.subarray(half), Buffer.alloc(half, Buffer.from(secondBand)));
    assert.equal(execute(input.subarray(0, -2)).output.status, 'incomplete');
  });
}

test('SSTV keeps uncertain VIS separate from image output and preserves the standard byte limit', () => {
  const input = recording('martin_m1', 60, 0);
  const result = cube.execute({operation: 'audio.signal.sstv', version: 1, inputs: {input}, parameters: {mode: 'martin_m1', sample_rate: rate}});
  assert.equal(result.output.status, 'vis_mismatch');
  assert.equal(result.output.vis, 60);
  assert.equal(result.image, undefined);
  assert.throws(() => cube.execute({operation: 'encoding.base64.encode', version: 1, inputs: {input}}), {code: 'resource_limit'});
});

test('SSTV checks PCM framing and its 120-second limit before decoding', () => {
  const execute = input => cube.execute({operation: 'audio.signal.sstv', version: 1, inputs: {input},
    parameters: {mode: 'robot36', sample_rate: rate}});
  assert.throws(() => execute(Uint8Array.of(1)), {code: 'invalid_input'});
  assert.throws(() => execute(new Uint8Array((120 * rate + 1) * 2)), {code: 'resource_limit'});
});

test('compiled SDK returns nonzero MFCC with an independently summed orthonormal DCT', () => {
  const bands = 20;
  const sampleRate = 8000;
  const fftSize = 8;
  const edges = Array.from({length: bands + 2}, (_, i) =>
    700 * Math.expm1(i * Math.log1p(sampleRate / 1400) / (bands + 1)));
  const logMel = edges.slice(0, bands).map((lo, i) => {
    const mid = edges[i + 1], hi = edges[i + 2];
    const power = [0, 1000, 2000, 3000, 4000].reduce((sum, bin, j) => {
      const weight = Math.max(0, Math.min((bin - lo) / (mid - lo), (hi - bin) / (hi - mid)));
      return sum + weight * (j === 0 || j === 4 ? 1 / 8 : 1 / 4);
    }, 0);
    return Math.log(Math.max(power, 1e-12));
  });
  const {output} = cube.execute({operation: 'audio.signal.mfcc', version: 1,
    inputs: {input: {real: [0, 0, 0, 0, 1, 0, 0, 0]}},
    parameters: {sample_rate: sampleRate, fft_size: fftSize, hop_size: fftSize, bands, coefficients: 4}});
  assert.deepEqual(output.frame_starts, [0]);
  for (const [k, row] of output.matrix.entries()) {
    const expected = Math.sqrt((k === 0 ? 1 : 2) / bands) * logMel.reduce((sum, value, n) =>
      sum + value * Math.cos(Math.PI * (n + 0.5) * k / bands), 0);
    assert.ok(Math.abs(row[0] - expected) < 1e-10, `MFCC ${k}: ${row[0]} vs ${expected}`);
  }
});

test('compiled SDK transports PCM and MIDI bytes through direct records', () => {
  const result = cube.execute({operation: 'audio.signal.phase_invert', version: 1,
    inputs: {input: {pcm: {data: Uint8Array.of(128, 192), channels: [0], start_frame: 7, frames: 2, format: {format_tag: 1, sample_rate: 8000, channels: 1, bits_per_sample: 8, block_align: 1, byte_rate: 8000}}}},
    parameters: {export: {bits_per_sample: 8, quantization: 'nearest_even', clip: 'error'}}});
  assert.deepEqual(result.pcm, Uint8Array.of(128, 64));
  assert.equal(result.output.audio.start_frame, 7);
  const file = Uint8Array.from(Buffer.from('TVRoZAAAAAYAAAABAeBNVHJrAAAADACQPECDYDwAAP8vAA==', 'base64'));
  const time = cube.execute({operation: 'midi.time.convert', version: 1,
    inputs: {input: {source: {smf: file}, queries: [{kind: 'tick', tick: 480}]}}});
  assert.deepEqual(time.output.answers[0].microseconds, {numerator: '500000', denominator: '1'});
});
