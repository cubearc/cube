const rate = 8000;
const pi2 = 2 * Math.PI;
const color = level => 1500 + 800 * level / 255;

export function recording(mode, vis, prefix, sampleRate = rate) {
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
