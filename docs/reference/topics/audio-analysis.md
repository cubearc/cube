# Audio analysis

Inspect audio metadata, extract exact PCM samples, or analyze waveforms,
frequencies and signal timing. Use the [synthetic WAVE fixture](../../guides/fixtures.md)
to try the examples.

## Supported audio

| Input | Supported subset |
| --- | --- |
| RIFF/WAVE | Little-endian integer PCM, format tag 1; 8/16/24/32-bit samples, 1–32 channels |
| Native FLAC | STREAMINFO and optional Vorbis comments; metadata only |

WAVE rejects compressed, float and extensible formats, RIFX, RF64 and multiple
data chunks. Metadata inspection skips payloads and admits at most 1 GiB of
physical input and 10,000 chunks.

```sh
cube audio inspect sample.wav --json
cube audio waveform sample.wav --channels 0 --bucket-frames 2 --json
```

## PCM frames and waveform data

A frame contains one sample per channel. Selections use zero-based absolute frame
indexes and ordered, unique channel indexes.

| Representation | Meaning |
| --- | --- |
| Raw sample bytes | Original little-endian storage |
| Interpreted 8-bit samples | Unsigned storage minus 128 |
| Interpreted 16/24/32-bit samples | Signed two's complement |
| Waveform bucket | Exact min/max signed amplitudes and absolute start frame; final partial bucket retained |

There is no resampling, normalization or downmix. Raw PCM is not a WAVE file;
retain its interpretation metadata. Waveform results are data, without plotting
or playback; sample rate supplies the time base.

### PCM extraction limits

| Resource | Maximum |
| --- | --- |
| Selected frames | 1,048,576 |
| Duration | 300 seconds |
| Source bytes | 64 MiB |
| Raw output | 8 MiB |
| Structured sample listing | 10,000 samples |

Waveform budgets also bound channel/bucket pairs. Sample-block operations use
direct APIs and have no pipeline adapters.

## Spectrum

`audio.spectrum` analyzes exactly N selected PCM frames with an FFT. No implicit
padding or truncation is applied; empty or short selections fail.

| Setting or result | Rule |
| --- | --- |
| N | Power of two from 8 to 16,384 |
| Channels | Independent, in caller order |
| Frequencies | `k * sample_rate / N`, including DC and Nyquist |
| Input amplitude | Signed/centered PCM divided by `2^(bits-1)` |
| Window | Periodic Hann by default; rectangular and periodic Hamming available |
| Magnitudes | Divide by window sum; double interior bins |
| Units | One-sided peak full-scale amplitude, not power density or dB |
| Silence | Zero magnitude |

Results are numeric arrays or CLI JSON. Floating-point tolerance is required;
cross-platform bit identity is not guaranteed. FFT computation uses RustFFT
without optional SIMD features or a native backend.

### Spectrum limits

PCM limits apply first. FFT output allows at most 65,536 channel/bin cells and
4 Mi `channels * N * log2(N)` work units.

## Spectrogram

`audio.spectrogram` uses the same FFT, window and amplitude rules. The matrix is
`[channel][window][bin]`. `frame_starts` and `times_seconds` refer to absolute
source starts, not window centers.

| Setting | Behavior |
| --- | --- |
| `hop_size` | 1–N |
| `final_window=drop` (default) | Keep full windows and report uncovered tail |
| `final_window=pad` | Visit each hop start before the end; zero-fill tails with full-window normalization |
| `valid_frames` | Source frames contributing to each window |
| Empty input | No windows |
| Short input with drop | No windows |

The entire matrix shares the 65,536-cell and 4 Mi work budgets, checked before
FFT planning. Results contain data without a plotting dependency.

## Bit extraction

`audio.bits.extract` visits selected frames, then channels in caller order, then
unique selected bit positions. Reverse traversal reverses frames only.

Bit 0 is the native storage LSB. Extraction does not center amplitudes, sign-extend
or normalize little-endian samples.

| Option or result | Rule |
| --- | --- |
| Packing | MSB-first or LSB-first |
| Incomplete byte | Reject, drop or zero-pad |
| Counts | Available, valid and dropped bits |
| Visited bits | At most 16 Mi |
| Output | At most 2 MiB exact bytes, without guessed text |

PCM bounds also apply. Packing uses the shared image packing types.

## Audio reversal

`audio.reverse` creates a minimal PCM WAV with only `fmt` and `data` chunks.
It reverses frames while preserving selected channel order, sample rate, integer
width and native sample bytes. Bytes within a sample are never reversed.

Reversing twice restores samples, but not omitted ancillary metadata. Allocation
is limited to 8 MiB plus WAV header/padding; sizes and byte rate are checked first.

The CLI creates a new file exclusively and removes its partial output on failure.
The SDK returns WAV bytes without writing a file.

## DTMF analysis

DTMF analysis measures nominal frequencies from
[ITU-T Q.23](https://www.itu.int/rec/T-REC-Q.23/en). It requires one channel at
8 kHz or higher.

| Frequency group | Hz |
| --- | --- |
| Rows | 697, 770, 852, 941 |
| Columns | 1,209, 1,336, 1,477, 1,633 |

Goertzel measurements use nonoverlapping rectangular windows. Frequency offsets,
speech, distortion and mixed boundaries can be inconclusive; results are
signal-analysis evidence, not certified telephony decoding.

### DTMF defaults

| Parameter | Default |
| --- | --- |
| Window | 40 ms |
| Minimum tone / gap | 80 ms / 40 ms |
| Minimum RMS level | −40 dBFS |
| Dominance over second row/column | 6 dB |
| Maximum absolute twist | 8 dB |
| Minimum pair energy ratio | 75% |

Thresholds are explicit parameters in discovery and CLI help. Events retain
candidate symbols, measurements, reasons and uncertainty. Only runs meeting all
thresholds have a non-null `symbol`, still labeled `candidate`. Silence is separate.

Timing tolerance is one window. Limits are 262,144 frames and 4,096 windows, with
eight fixed frequency measurements per frame. There is no automatic frequency
search or device access.

## Morse detection and transcription

Detection measures tone intervals; transcription interprets their timing. These
are separate operations.

### Tone detection

`audio.morse.detect` requires one channel at 8 kHz or higher and a caller-supplied
frequency of at least 100 Hz and below Nyquist.

| Parameter | Default |
| --- | --- |
| Rectangular window | 10 ms |
| Minimum RMS level | −40 dBFS |
| Nominal-tone energy ratio | 80% |

Below-level windows are silence. Audible or partial windows without enough
expected tone energy remain uncertain. Adjacent equal states merge into absolute
frame intervals. Resolution is one window; limits are 262,144 frames and 4,096 windows.

### Timing interpretation

`audio.morse.transcribe` requires a dot duration of 40–1,000 ms. Relative tolerance
is 0–40%, default 20%.

[International Morse timing](https://www.itu.int/rec/R-REC-M.1677/en) uses 1/3-unit
tones and 1/3/7-unit internal gaps. Boundary silence is ignored.

Invalid, noncontiguous or overlapping ranges fail. Uncertain or ambiguous timing
returns no text. Recognized tokens use the Morse text decoder; unsupported
sequences retain tokens and `unsupported_tokens` without inventing letters.

No frequency search, speed estimation, radio capture or forced transcription occurs.

## FLAC metadata

`audio.metadata.inspect` reads native FLAC STREAMINFO and one optional
Vorbis-comment block. MP3, Ogg, ID3-prefixed FLAC and reserved block types are
unsupported.

| Result | Interpretation |
| --- | --- |
| Rate, channels, bit depth | Declared metadata |
| Comments | Duplicate key/value entries preserved |
| Block offsets | Source positions |
| Duration | Millisecond precision; zero total samples means unknown |
| Declared MD5 | `null` when absent or all zero; never verified |

A metadata result does not establish a valid audio stream. Audio payload,
artwork and uninterpreted blocks are not expanded.

### FLAC limits

| Resource | Maximum |
| --- | --- |
| Physical source | 1 GiB |
| Total metadata | 1 MiB |
| Blocks / comments | 256 |
| Vendor or comment field | 64 KiB |
| Exported text | 16 KiB |

Framing, extents and comment lengths are checked before Lofty parsing.
Duplicate STREAMINFO/comment blocks, truncation and invalid text fail.
No audio payload is read, transcoded or decompressed.

The native-FLAC entry rejects ID3 before parsing and changes no parser-global
settings. Format rules follow [RFC 9639](https://www.rfc-editor.org/rfc/rfc9639).
For media containers, see [Video](video-container-metadata.md).

## Signal transforms and stereo processing

The versioned direct profiles accept the named inputs shown in the
[operation reference](../operations.md). Numeric samples are finite f64.
Profiles that accept PCM use the existing selected-sample record, including
its absolute frame origin. Mono analyses require one explicitly selected channel.

| Profile | Result and convention |
| --- | --- |
| `audio.signal.fft`, `.dft` | Complex values, forward negative exponent and inverse positive exponent. Defaults are no forward scaling and inverse scaling by 1/N. The full signed frequency axis is optional. DFT is the direct sum on up to 256 values. |
| `audio.signal.stft` | Complex frames with absolute start positions, valid lengths and a nonnegative half-spectrum. Periodic Hann, Hamming or rectangular windows and explicit drop/pad behavior. |
| `audio.signal.hilbert` | Periodic analytic signal. DC and even-length Nyquist occur once, positive bins are doubled and negative bins are zeroed. Envelope is optional. |
| `audio.signal.goertzel` | Ordered complex DTFT measurements, preserving repeated frequencies. Peak amplitude uses 2/N except at DC and Nyquist, which use 1/N. |
| `audio.signal.dct`, `.haar` | Orthonormal DCT-II/III on real vectors or rectangular matrices, and orthonormal Haar on power-of-two lengths with explicit inverse bands. |
| `audio.signal.peaks` | Plateau peaks use the lower midpoint. Optional bounded prominence precedes greedy distance selection. Ties favor lower indexes. |
| `audio.signal.mid_side`, `.phase_invert` | Normalized planar channels, with optional nearest-even integer PCM export. Choose clipping error or saturation with a count. |
| `audio.signal.resample` | Fixed symmetric 16-lobe Blackman-windowed sinc on an integer rate ratio from 1/16 to 16. Zero extension applies at edges and the symmetric kernel has zero compensated delay. Output length is floor(input frames × target rate / source rate). The start-frame quotient and remainder preserve the source origin. |
| `audio.signal.features` | RMS and zero crossings on unwindowed frames. Centroid uses peak-amplitude bins. Flux is the L2 norm of positive changes in normalized magnitudes. |
| `audio.signal.mel`, `.mfcc` | HTK triangles on the actual Hann STFT bins. Mel returns one-sided linear power. MFCC applies ln(max(power, 1e-12)) and orthonormal DCT-II, including C0. |
| `audio.signal.chroma` | Power summed into 12 equal-tempered classes above C0, with ties to the lower semitone. Optional L1 normalization is per frame. |

FFT and STFT share RustFFT 6.4.1 with the existing spectrum analysis. DCT conformance
uses the orthonormal convention with the zero-frequency coefficient scaled separately.
[RustFFT 6.4.1](https://docs.rs/rustfft/6.4.1/rustfft/),
[FFTW cosine transforms](https://www.fftw.org/fftw3_doc/Real-even_002fodd-DFTs-_0028cosine_002fsine-transforms_0029.html).

## Offline FSK and SSTV

`audio.signal.bell202` measures Bell 202 at 1,200 baud with 1,200 Hz mark and
2,200 Hz space. `audio.signal.rtty` uses 500/11 baud, a 170 Hz shift and explicitly
selected polarity. RTTY accepts either mono samples or observed half-symbols.
For both signals, `symbol_start` puts the first unit on the caller's sample
boundary and subsequent boundaries use integer-floor rational clocks. The
report retains timed measurements and ambiguous bits. Bell 202 UART 8N1 exposes
bytes only for complete qualified frames. RTTY requires 1 start, 5 LSB-first
data bits and 1½ stop bits. Its optional ITA2 output keeps LETTERS and FIGURES
state and unknown units. [ITU-T S.1](https://www.itu.int/rec/T-REC-S.1-199303-I),
[minimodem 0.24 reference transmitter](https://github.com/kamalmostafa/minimodem/tree/minimodem-0.24-1).

`audio.signal.sstv` accepts signed mono PCM16LE at 8–48 kHz. Choose Robot36
(320 × 240), Martin M1 or Scottie S1 (320 × 256), the sample origin, and whether
the supplied interval starts with VIS. VIS parity/mode, sync evidence and
uncertain components are reported. The caller supplies alignment. The profile
uses fixed mode clocks and decodes each scan with a local frequency estimate.
Robot36 reconstructs RGB from paired luma and red/blue color-difference lines.
Inputs are capped at 120 seconds and 6 Mi samples. For a Play-sized example,
supply an aligned scanline slice. Robot36 requires complete even/odd pairs.
[N7CXI SSTV timing and VIS tables](https://www.classicsstv.com/downloads/daytonpaper.pdf).

## Standard MIDI Files

`midi.smf.parse` validates format 0, 1 or 2 and returns ordered tracks and
events with source offsets, running-status evidence, delta and absolute
ticks, and raw metadata and SysEx bytes. The parser is limited to 16 MiB,
256 tracks, 65,536 events and 1 MiB of opaque payload. VLQ encoding and
decoding cover the unsigned 28-bit range using the shortest one- to four-byte
representation. The decoder reports the bytes consumed so callers can continue
at the next field. [Standard MIDI Files](https://midi.org/standard-midi-files).

`midi.time.convert` accepts SMF bytes or an explicit tempo map. PPQN starts
at 500,000 µs per quarter note, with the last tempo at a tick winning. Format 1
uses track 0 unless the caller selects merge. Format 2 requires an explicit
track. SMPTE uses the fixed division, including the exact 30,000/1,001
drop-frame rate. Reduced microsecond rationals use decimal string fields.
Inverse lookup supports floor, ceil and nearest with ties to even.

`midi.pitch.map` uses twelve-tone equal temperament, with A4 = 440 Hz by
default. Histogram weights are counts or supplied durations. Percussion
lookup uses the General MIDI Level 1 channel-10 table. Fret lookup uses the
supplied open-string tuning. [General MIDI Level 1](https://midi.org/general-midi-level-1).

### Backend choices

The fixed resampler evaluates a centered Blackman-windowed sinc with a
documented per-output sample budget. Rubato's fixed FFT mode operates on
ratio-aligned chunks. A direct kernel makes the exact length and boundary
behavior part of this profile.
[Rubato 0.16.2 fixed FFT API](https://docs.rs/rubato/0.16.2/rubato/struct.FftFixedInOut.html),
[Blackman windowed-sinc reference](https://www.analog.com/media/en/technical-documentation/dsp-book/dsp_book_Ch16.pdf).

The SMF parser validates lengths, grammar and aggregate limits before it
retains events. Midly 0.5.3 provides strict parsing with parallelism disabled
as an option. Raw event offsets, running-status provenance and the resource
preflight still need an independent byte walk, which the Core implementation
uses for its result. [Midly 0.5.3 configuration](https://docs.rs/midly/0.5.3/midly/).

The offline FSK profiles use two generalized Goertzel measurements and solve
the sine/cosine least-squares system for each candidate. This permits explicit
frequencies on short intervals between FFT bins. Minimodem 0.24 (GPL-3.0 or
later) produced independent recordings for qualification.

The SSTV implementation uses N7CXI's fixed timing for each mode. Scottie S1
has green/blue before its internal sync, red after sync, and a separate sync
at the start of the first scan. The reviewed slowrx 0.9.0 candidate is
MIT-licensed with ISC ancestry and requires Rust 1.88. It also performs
acquisition and accepts more modes. The Cube decoder fits the narrower
explicitly aligned contract, reports per-line evidence and runs through the
same Rust on native and Wasm targets.
[slowrx 0.9.0 source and license](https://docs.rs/crate/slowrx/0.9.0).
