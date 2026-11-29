# Historical encodings and media

Use an explicit profile to inspect historical files or convert their text and
symbols. Byte ports preserve the exact source. Reports identify file offsets
from zero and address ranges in the source format's units.

Send named `inputs` and `parameters` to
`cube legacy profile <command> --input request.json`. For byte inputs use a
canonical Base64 object such as `{"base64":"AQhB"}`. Results use the same
wire format. Use `--output result.bin --output-port payload` to write a byte
port into a new file.

```sh
cube legacy profile load-segments --text '{"inputs":{"input":{"base64":"AQhB"}},"parameters":{"profile":"c64_prg","retain_payload":true}}'
```

The result gives a segment at load address 2049, a one-byte span at file offset
2 and the optional `payload` port containing byte `41` hex.

## Text and symbols

| Commands | Required profile or parameters | Result |
| --- | --- | --- |
| `code-page-encode`, `code-page-decode` | `cp437` or `cp037` | Exact scalar and byte conversion. Control scalars are preserved. |
| `retro-text-encode`, `retro-text-decode` | `petscii_upper_graphics`, `petscii_lower_upper`, `atascii` or `apple_ii_text` | Exact tokens and, when reversible, plain text. |
| `ita2-encode`, `ita2-decode` | Initial shift defaults to `letters` | Text, original 5-bit codes and compact shift evidence. |
| `punch-card-encode`, `punch-card-decode` | `ibm_029` or `hollerith_numeric` | One list of masks or one string per card. |
| `keyboard` | `ps2_set2` with the `data` port or `usb_hid_1_7` with `usages` | Transition events or named page 0x07 usage observations. |

- Code pages use the Unicode Consortium mapping table revision 2.00 dated
  1996-04-24. CP437 bytes below 0x20 represent controls. Inputs up to 1 MiB
  are accepted. Mappings use exact Unicode scalars and reject substitutions.
  [CP437 table](https://www.unicode.org/Public/MAPPINGS/VENDORS/MICSFT/PC/CP437.TXT), [CP037 table](https://www.unicode.org/Public/MAPPINGS/VENDORS/MICSFT/EBCDIC/CP037.TXT).
- Historical text uses up to 65,536 source bytes or tokens. Each token retains
  its byte, class and three flags. Bit 0 is the original high bit, bit 1 is the
  PETSCII lower/upper state, and bit 2 is reverse video. PETSCII mode and reverse
  controls report the state after the byte. Each call resets to the requested
  character set with reverse off. The token input recreates exact bytes after
  validating those fields. Plain text uses canonical unshifted letters,
  digits and punctuation where byte inversion is exact. Apple II uses
  high-bit monitor output and maps carriage return to newline. Low-bit Apple II
  tokens retain inverse and flashing classes. Text containing
  graphics, alternate forms or state changes returns its tokens. [Commodore 64 programmer's guide](https://www.commodore.ca/manuals/c64_programmers_reference/c64-programmers_reference-guide.pdf), [De Re Atari](https://www.atariarchives.org/dere/), [Apple //e reference manual](https://mirrors.apple2.org.za/ftp.apple.asimov.net/documentation/misc/A2%20REF%20MAN%20030-0357-B%201982.pdf).
- ITA2 code lists have up to 65,536 units. Packed output uses an explicit
  `bit_order`. Packed input requires `data` and `packing` with exact
  `valid_bits` and zero padding. Evidence is one character per code unit.
  `T` is text, `L` and `F` select letters and figures, `W` is spacing or
  line control, `Z` is NUL, `B` is bell, and `U` is unassigned. Shift
  resets per invocation. [ITU-T S.1, March 1993](https://www.itu.int/rec/T-REC-S.1/en).
- Card masks use bits 11 through 0 in row order 12, 11, 0, 1 through 9.
  `standard_width` requires 80 columns and `pad_spaces` allows shorter
  input during encoding. The numeric subset accepts digits and space.
  Batches allow 10,000 cards and 800,000 columns. The IBM 029 map uses
  the period's canonical printing graphic. The unprinted 0-2-8 pattern is
  rejected on the text decode path. [IBM 29 maintenance manual, S225-3357-3, Figure 4-40](https://www.ed-thelen.org/comp-hist/IBM029-Field-Eng-Maint-Man-r.pdf).
- Keyboard reports retain exact Set 2 bytes and offsets, including extended
  keys, Pause and Print Screen. Enable `allow_unknown` to retain unassigned
  codes as raw observations. Incomplete sequences still fail. Batches allow
  up to 65,536 bytes or HID usages. The HID names come from the JSON attachment
  to the USB-IF release. [IBM PS/2 hardware interface reference, May 1988](https://bitsavers.org/pdf/ibm/pc/ps2/Personal_System_2_Hardware_Interface_Technical_Reference_May88.pdf), [USB HID Usage Tables 1.7](https://www.usb.org/sites/default/files/hut1_7.pdf).

## File and disk structure

| Command | Addressing and results | Source ceiling |
| --- | --- | --- |
| `load-segments` | C64 PRG or Atari XEX. XEX reports inclusive ranges, ordered overlaps and RUN/INIT fragments. Enable `reject_overlaps` or request up to 64 KiB of `payload`. | 1 MiB, 4096 segments |
| `atr` | ATR paragraph count and flags. Optional sector number starts at 1. Mixed 256-byte images begin with three 128-byte sectors. | 16 MiB, 65,536 sectors |
| `atari-st` | Explicit tracks, sides, sectors per track and sector bytes. The boot BPB validates the geometry. Optional sector index starts at 0. | 32 MiB |
| `fat` | Caller supplies `partition_offset` in bytes, including zero for a standalone volume. Cluster count selects FAT12 or FAT16. Optional zero-based `entry` returns up to 16 MiB of exact file data. | 32 MiB, 10,000 entries, depth 16 |
| `d64` | Original 35-track 1541 geometry, BAM, directory, PRG/SEQ chains and optional error table. Zero-based `entry` selects a file. | 174,848 or 175,531 bytes |
| `apple-dos` | Apple DOS 3.3 VTOC and catalog with DOS order by default. `sector_order: "prodos"` changes layout only. A selected file returns allocated data sectors with internal sparse holes zero-filled. | 143,360 bytes |
| `dos-layout` | `com` returns the range at 0x100. `mz` checks declared pages, relocation words and segment/register fields. Secondary PE signature location is reported when present. | COM 65,280 bytes, MZ 16 MiB |
| `tos-prg` | GEMDOS 0x601A, big-endian text/data/BSS lengths, original DRI symbols and relocation deltas. | 16 MiB, 65,536 relocations |
| `escp` | `escp2_24_pin` covers reset, line spacing, styles, tab stops and 8/24-dot bit images. Reported payload spans preserve opaque graphics bytes. Unrecognized escapes fail at the command byte. | 1 MiB, 65,536 tokens |

File data is handled as inert evidence. Cycle, shared-sector, overlap and length
checks run before returning the associated result. FAT directory names preserve
raw bytes in hex alongside CP437 8.3 display names. Apple DOS file output
includes any file-type header and final-sector padding. Use file type and format
knowledge to interpret those bytes.

Format references include the [Microsoft FAT specification, revision 1.03](https://www.pcjs.org/documents/papers/microsoft/MS_FAT_OVERVIEW_103-2000-12-06.pdf),
[MS-DOS Encyclopedia](https://www.pcjs.org/documents/books/mspl13/msdos/encyclopedia/section2/),
[Jindroush ATR](https://www.atarimax.com/jindroush.atari.org/afmtatr.html),
[Jindroush XEX](https://www.atarimax.com/jindroush.atari.org/afmtbin.html),
[Atari GEMDOS](https://www.bitsavers.org/pdf/atari/ST/Atari_ST_GEM_Programming_1986/GEM_0042.pdf),
[Atari BIOS](https://www.bitsavers.org/pdf/atari/ST/Atari_ST_GEM_Programming_1986/GEM_0087.pdf),
[VICE D64](https://vice-emu.sourceforge.io/vice_17.html),
[Apple DOS 3.3 reference](https://archive.org/details/AppleDOS33ReferenceManual) and
[Epson ESC/P reference, C-177 through C-178](https://files.support.epson.com/pdf/general/escp2ref.pdf).

## BASIC and instruction data

`linked-basic-encode` and `linked-basic-decode` use either `commodore_v2`
or `applesoft`. The Commodore origin defaults to 0x0801 on unwrapped input
and encoding. Select `prg_wrapper` explicitly to include a C64 load word.
Applesoft requires `load_address`. Reports retain original line bytes and
distinct Quote, REM and DATA spans. When a listing cannot recreate the exact
bytes, pass the reported line number and `raw_hex` back through the encoder's
`lines` input. Source images are limited to 64 KiB, 10,000 lines and 1 MiB
of listings. [Commodore 64 programmer's guide](https://www.commodore.ca/manuals/c64_programmers_reference/c64-programmers_reference-guide.pdf),
[Applesoft program files](https://ciderpress2.com/formatdoc/BASIC-notes.html).

`atari-basic` requires `revision_b` or `revision_c`. Reports include SAVE
ranges, variable records, exact packed decimal values, line records and
variable references. The immediate line, when present, remains in the line
table. The listing covers saved program lines. Inputs are limited to 64 KiB
and 10,000 statements. [De Re Atari](https://www.atariarchives.org/dere/),
[Atari SAVE file layout](https://www.atarimax.com/jindroush.atari.org/afmtbas.html).

`instructions` takes `nmos_6502` or `mc68000` and an explicit `origin`.
MC68000 requires an even origin. A report includes raw bytes, offset, length,
address, typed operands and an explicit invalid or truncated status where
applicable. It reads at most 64 KiB and returns at most 4 MiB. The original
profiles were qualified separately against the documented instruction sets.
Rust uses decode entry points from `mos-6502 0.25.0` and `m68000 0.2.3`.
[MOS Technology programming manual, 1976](https://www.bitsavers.org/components/mosTechnology/6500-50A_MCS6500pgmManJan76.pdf),
[Motorola MC68000 user manual](https://www.nxp.com/products/MC68000).
