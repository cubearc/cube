"""Native operations. Invalid encoded input or an empty XOR key raises ValueError."""

from collections.abc import Iterator
from os import PathLike
from typing import Any, BinaryIO, Literal, NotRequired, TypedDict

def block_encrypt_blocks(
    data: bytes,
    key: bytes,
    profile: Literal[
        "des_fips46_v1",
        "tdes_ede2_v1",
        "tdes_ede3_v1",
        "blowfish_be_v1",
        "idea_v1",
        "rc2_rfc2268_v1",
        "camellia_rfc3713_v1",
        "serpent_final_v1",
        "cast128_rfc2144_v1",
        "cast256_rfc2612_v1",
        "aria_rfc5794_v1",
        "twofish_v1",
        "sm4_gmt0002_v1",
        "kuznyechik_rfc7801_v1",
        "magma_rfc8891_v1",
        "gift128_v1",
        "xtea32_le_v1",
        "rc5_32_12_16_le_v1",
        "rc6_32_20_v1",
        "speck32_64_be_v1",
        "speck48_72_be_v1",
        "speck48_96_be_v1",
        "speck64_96_be_v1",
        "speck64_128_be_v1",
        "speck96_96_be_v1",
        "speck96_144_be_v1",
        "speck128_128_be_v1",
        "speck128_192_be_v1",
        "speck128_256_be_v1",
        "rijndael_128_v1",
        "rijndael_160_v1",
        "rijndael_192_v1",
        "rijndael_224_v1",
        "rijndael_256_v1",
        "skipjack_nist_v1",
        "noekeon_direct_v1",
        "lea_v1",
        "present80_v1",
        "present128_v1",
        "gost28147_test_le_v1",
        "gost28147_cryptopro_a_le_v1",
        "gost28147_cryptopro_b_le_v1",
        "gost28147_cryptopro_c_le_v1",
        "tea32_be_v1",
        "shacal2_be_v1",
        "twine80_v1",
        "twine128_v1",
        "hight_v1",
        "misty1_rfc2994_v1",
        "kasumi_3gpp_v1",
        "simon32_64_be_v1",
        "simon48_72_be_v1",
        "simon48_96_be_v1",
        "simon64_96_be_v1",
        "simon64_128_be_v1",
        "simon96_96_be_v1",
        "simon96_144_be_v1",
        "simon128_128_be_v1",
        "simon128_192_be_v1",
        "simon128_256_be_v1",
        "skinny64_64_v1",
        "skinny64_128_v1",
        "skinny64_192_v1",
        "skinny128_128_v1",
        "skinny128_256_v1",
        "skinny128_384_v1",
        "safer_k64_6_v1",
        "safer_k128_12_v1",
        "safer_sk64_6_v1",
        "safer_sk128_10_v1",
        "safer_k128_10_v1",
        "safer_sk64_8_v1",
        "anubis_original_v1",
        "anubis_tweaked_v1",
        "khazad_v1",
        "square_v1",
        "seed_rfc4269_v1",
        "clefia_rfc6114_v1",
        "mars_final_le_v1",
        "crypton10_le_v1",
        "e2_ntt_v1",
        "craft_2020_v1",
        "crypton_original_le_v1",
        "boron128_v1",
        "boron80_v1",
        "gift64_v1",
        "hierocrypt3_2001_be_v1",
        "hierocrypt_l1_nessie_be_v1",
        "katan32_be_v1",
        "katan48_be_v1",
        "katan64_be_v1",
        "klein64_v1",
        "klein80_v1",
        "klein96_v1",
        "ktantan32_be_v1",
        "ktantan48_be_v1",
        "ktantan64_be_v1",
        "lblock_corrected_v1",
        "led128_v1",
        "led64_v1",
        "midori128_v1",
        "midori64_v1",
        "noekeon_indirect_be_v1",
        "piccolo128_be_v1",
        "piccolo80_be_v1",
        "pride_original_v1",
        "prince_original_v1",
        "rectangle128_be_v1",
        "rectangle80_be_v1",
    ],
    *,
    effective_key_bits: int | None = None,
    tweak: bytes | None = None,
) -> bytes:
    """Raw reference blocks without padding or authentication."""
    ...

def block_decrypt_blocks(
    data: bytes,
    key: bytes,
    profile: Literal[
        "des_fips46_v1",
        "tdes_ede2_v1",
        "tdes_ede3_v1",
        "blowfish_be_v1",
        "idea_v1",
        "rc2_rfc2268_v1",
        "camellia_rfc3713_v1",
        "serpent_final_v1",
        "cast128_rfc2144_v1",
        "cast256_rfc2612_v1",
        "aria_rfc5794_v1",
        "twofish_v1",
        "sm4_gmt0002_v1",
        "kuznyechik_rfc7801_v1",
        "magma_rfc8891_v1",
        "gift128_v1",
        "xtea32_le_v1",
        "rc5_32_12_16_le_v1",
        "rc6_32_20_v1",
        "speck32_64_be_v1",
        "speck48_72_be_v1",
        "speck48_96_be_v1",
        "speck64_96_be_v1",
        "speck64_128_be_v1",
        "speck96_96_be_v1",
        "speck96_144_be_v1",
        "speck128_128_be_v1",
        "speck128_192_be_v1",
        "speck128_256_be_v1",
        "rijndael_128_v1",
        "rijndael_160_v1",
        "rijndael_192_v1",
        "rijndael_224_v1",
        "rijndael_256_v1",
        "skipjack_nist_v1",
        "noekeon_direct_v1",
        "lea_v1",
        "present80_v1",
        "present128_v1",
        "gost28147_test_le_v1",
        "gost28147_cryptopro_a_le_v1",
        "gost28147_cryptopro_b_le_v1",
        "gost28147_cryptopro_c_le_v1",
        "tea32_be_v1",
        "shacal2_be_v1",
        "twine80_v1",
        "twine128_v1",
        "hight_v1",
        "misty1_rfc2994_v1",
        "kasumi_3gpp_v1",
        "simon32_64_be_v1",
        "simon48_72_be_v1",
        "simon48_96_be_v1",
        "simon64_96_be_v1",
        "simon64_128_be_v1",
        "simon96_96_be_v1",
        "simon96_144_be_v1",
        "simon128_128_be_v1",
        "simon128_192_be_v1",
        "simon128_256_be_v1",
        "skinny64_64_v1",
        "skinny64_128_v1",
        "skinny64_192_v1",
        "skinny128_128_v1",
        "skinny128_256_v1",
        "skinny128_384_v1",
        "safer_k64_6_v1",
        "safer_k128_12_v1",
        "safer_sk64_6_v1",
        "safer_sk128_10_v1",
        "safer_k128_10_v1",
        "safer_sk64_8_v1",
        "anubis_original_v1",
        "anubis_tweaked_v1",
        "khazad_v1",
        "square_v1",
        "seed_rfc4269_v1",
        "clefia_rfc6114_v1",
        "mars_final_le_v1",
        "crypton10_le_v1",
        "e2_ntt_v1",
        "craft_2020_v1",
        "crypton_original_le_v1",
        "boron128_v1",
        "boron80_v1",
        "gift64_v1",
        "hierocrypt3_2001_be_v1",
        "hierocrypt_l1_nessie_be_v1",
        "katan32_be_v1",
        "katan48_be_v1",
        "katan64_be_v1",
        "klein64_v1",
        "klein80_v1",
        "klein96_v1",
        "ktantan32_be_v1",
        "ktantan48_be_v1",
        "ktantan64_be_v1",
        "lblock_corrected_v1",
        "led128_v1",
        "led64_v1",
        "midori128_v1",
        "midori64_v1",
        "noekeon_indirect_be_v1",
        "piccolo128_be_v1",
        "piccolo80_be_v1",
        "pride_original_v1",
        "prince_original_v1",
        "rectangle128_be_v1",
        "rectangle80_be_v1",
    ],
    *,
    effective_key_bits: int | None = None,
    tweak: bytes | None = None,
) -> bytes:
    """Raw reference blocks; success does not verify the key or integrity."""
    ...

class PrimeIndex(TypedDict):
    alphabet: str
    first_index: int
    max_prime: int

class PrimeNumberParameters(TypedDict):
    profile: Literal["indexed_primes_v1"]
    index: PrimeIndex

class PrimeProductParameters(TypedDict):
    profile: Literal["prime_multiset_v1"]
    index: PrimeIndex
    max_factor_checks: int

class ModuloParameters(TypedDict):
    profile: Literal["affine_residue_v1"]
    alphabet: str
    modulus: int
    multiplier: str
    offset: str
    token_origin: Literal[0, 1]

class TriliteralParameters(TypedDict):
    profile: Literal["ordered_ternary_v1"]
    alphabet: str
    trits: str

class NumericEncodedReport(TypedDict):
    tokens: list[str]
    table: list[HomophonicEntry]
    definition_sha256: str

class NumericDecodedReport(TypedDict):
    text: str
    table: list[HomophonicEntry]
    definition_sha256: str

class PrimeProductCount(TypedDict):
    symbol: str
    count: int

class PrimeProductGroup(TypedDict):
    product: str
    counts: list[PrimeProductCount]
    canonical_text: str
    scalar_count: int

class PrimeProductReport(TypedDict):
    groups: list[PrimeProductGroup]
    table: list[HomophonicEntry]
    factor_checks: int
    definition_sha256: str

def prime_number_encode(
    text: str, parameters: PrimeNumberParameters
) -> NumericEncodedReport: ...
def prime_number_decode(
    tokens: list[str], parameters: PrimeNumberParameters
) -> NumericDecodedReport: ...
def prime_multiplication_encode(
    groups: list[str], parameters: PrimeProductParameters
) -> PrimeProductReport: ...
def prime_multiplication_decode(
    products: list[str], parameters: PrimeProductParameters
) -> PrimeProductReport: ...
def modulo_encode(text: str, parameters: ModuloParameters) -> NumericEncodedReport: ...
def modulo_decode(
    tokens: list[str], parameters: ModuloParameters
) -> NumericDecodedReport: ...
def triliteral_encode(
    text: str, parameters: TriliteralParameters
) -> NumericEncodedReport: ...
def triliteral_decode(
    tokens: list[str], parameters: TriliteralParameters
) -> NumericDecodedReport: ...

class AlphabetParameters(TypedDict):
    profile: Literal[
        "al_bhed_english_ffx_v1",
        "hylian_skyward_dcode_v1",
        "sheikah_botw_dcode_v1",
        "daedric_names_dcode_v1",
        "futurama_alien1_dcode_v1",
        "bill_cipher_dcode_v1",
        "gnommish_disney_2020_v1",
        "theban_trithemius_1518_v1",
        "celestial_agrippa_ch30_v1",
        "malachim_agrippa_ch30_v1",
        "magi_ambrosius_1539_v1",
        "enochian_peterson_2022_v1",
        "moon_english_1877_v1",
        "dancing_men_doyle_1905_v1",
        "alphabetum_kaldeorum_hahn_2004_v1",
        "aurebesh_ucsur_2016_v1",
        "standard_galactic_ucsur_2019_v1",
        "pigpen_haverhill_pairs_v1",
        "tic_tac_toe_dcode_v1",
        "templars_bothwell_gosse_v1",
        "betamaze_cliff_2006_v1",
        "clock_quarter_hour_zero_v1",
        "birds_nrtech_four_features_v1",
    ]

class AlphabetProvenance(TypedDict):
    source_id: str
    profile_id: Literal[
        "al_bhed_english_ffx_v1",
        "hylian_skyward_dcode_v1",
        "sheikah_botw_dcode_v1",
        "daedric_names_dcode_v1",
        "futurama_alien1_dcode_v1",
        "bill_cipher_dcode_v1",
        "gnommish_disney_2020_v1",
        "theban_trithemius_1518_v1",
        "celestial_agrippa_ch30_v1",
        "malachim_agrippa_ch30_v1",
        "magi_ambrosius_1539_v1",
        "enochian_peterson_2022_v1",
        "moon_english_1877_v1",
        "dancing_men_doyle_1905_v1",
        "alphabetum_kaldeorum_hahn_2004_v1",
        "aurebesh_ucsur_2016_v1",
        "standard_galactic_ucsur_2019_v1",
        "pigpen_haverhill_pairs_v1",
        "tic_tac_toe_dcode_v1",
        "templars_bothwell_gosse_v1",
        "betamaze_cliff_2006_v1",
        "clock_quarter_hour_zero_v1",
        "birds_nrtech_four_features_v1",
    ]
    source_url: str
    source_sha256: str
    definition_sha256: str

class AlphabetReading(TypedDict):
    token_index: int
    alternatives: list[str]

class AlphabetEncodedReport(TypedDict):
    tokens: list[str]
    provenance: AlphabetProvenance

class AlphabetDecodedReport(AlphabetEncodedReport):
    readings: list[AlphabetReading]

def alphabet_encode(
    units: list[str], parameters: AlphabetParameters
) -> AlphabetEncodedReport: ...
def alphabet_decode(
    tokens: list[str], parameters: AlphabetParameters
) -> AlphabetDecodedReport: ...

class SolresolParameters(TypedDict):
    profile: Literal["gajewski_1902_monosyllables_v1"]

class SolresolProvenance(TypedDict):
    source_id: str
    profile_id: Literal["gajewski_1902_monosyllables_v1"]
    source_url: str
    source_sha256: str
    definition_sha256: str

class SolresolReading(TypedDict):
    token_index: int
    alternatives: list[str]

class SolresolEncodedReport(TypedDict):
    tokens: list[str]
    provenance: SolresolProvenance

class SolresolDecodedReport(SolresolEncodedReport):
    readings: list[SolresolReading]

def solresol_encode(
    terms: list[str], parameters: SolresolParameters
) -> SolresolEncodedReport: ...
def solresol_decode(
    tokens: list[str], parameters: SolresolParameters
) -> SolresolDecodedReport: ...

class KeyPhraseParameters(TypedDict):
    phrase: str

class KeyPhraseRecord(TypedDict):
    byte_offset: int
    input: str
    alternatives: list[str]
    mapped: bool

class KeyPhraseReadings(TypedDict):
    ambiguous: bool
    records: list[KeyPhraseRecord]
    definition_sha256: str

class KeyPhraseEncodedReport(KeyPhraseReadings):
    text: str

class KeyPhraseDecodedReport(KeyPhraseReadings):
    text: str | None

class ArnoldParameters(TypedDict):
    profile: Literal["arnold_paged_words_v1"]
    source_id: str
    index_base: Literal[0, 1]
    choice: Literal["first", "round_robin"]

class WordCoordinate(TypedDict):
    page: int
    line: int
    word: int

class ArnoldReport(TypedDict):
    words: list[str]
    coordinates: list[WordCoordinate]
    source_id: str
    source_sha256: str
    definition_sha256: str

def key_phrase_encode(
    text: str, parameters: KeyPhraseParameters
) -> KeyPhraseEncodedReport: ...
def key_phrase_decode(
    text: str, parameters: KeyPhraseParameters
) -> KeyPhraseDecodedReport: ...
def arnold_encode(
    pages: list[str], words: list[str], parameters: ArnoldParameters
) -> ArnoldReport: ...
def arnold_decode(
    pages: list[str], coordinates: list[WordCoordinate], parameters: ArnoldParameters
) -> ArnoldReport: ...

class HeadlinesParameters(TypedDict):
    profile: Literal["aca_base"]
    hat: str
    key: str
    setting: str
    punctuation: Literal["preserve", "aca_printed"]

class HeadlinesReport(TypedDict):
    headlines: list[str]
    alphabet: str
    mappings: list[str]
    definition_sha256: str

def headlines_encode(
    headlines: list[str], parameters: HeadlinesParameters
) -> HeadlinesReport: ...
def headlines_decode(
    headlines: list[str], parameters: HeadlinesParameters
) -> HeadlinesReport: ...

class NumberedKeyParameters(TypedDict):
    alphabet: str
    key: str
    preparation: Literal["exact", "ascii_lowercase_letters"]
    rotation: int
    origin: str
    width: int
    choice: Literal["first", "round_robin"]

class NumberedKeyEntry(TypedDict):
    symbol: str
    tokens: list[str]

class NumberedKeyReport(TypedDict):
    text: str
    tokens: list[str]
    table: list[NumberedKeyEntry]
    definition_sha256: str

def numbered_key_encode(
    text: str, parameters: NumberedKeyParameters
) -> NumberedKeyReport: ...
def numbered_key_decode(
    tokens: list[str], parameters: NumberedKeyParameters
) -> NumberedKeyReport: ...

class CadenusParameters(TypedDict):
    keyword: str
    padding: NotRequired[str | None]
    original_length: NotRequired[int | str | None]

class SwagmanParameters(TypedDict):
    key: list[list[int]]
    padding: NotRequired[str | None]
    original_length: NotRequired[int | str | None]

class NihilistTranspositionParameters(TypedDict):
    key: list[int]
    convention: Literal["writing_in", "taking_out"]
    readout: Literal["rows", "columns"]
    padding: NotRequired[str | None]
    original_length: NotRequired[int | str | None]

class TableReport(TypedDict):
    text: str
    original_length: int
    padding_count: int

class UbchiParameters(TypedDict):
    key_phrase: str
    nulls: str

class UbchiReport(TypedDict):
    text: str
    original_length: int
    null_count: int

class CmBifidParameters(TypedDict):
    input_square: str
    output_square: str
    period: int | str

class VicEnglish2010Parameters(TypedDict):
    phrase: str
    mnemonic: str
    date_digits: str
    personal_number: int | str
    message_indicator: str
    split_at: int | str
    padding: str

def cadenus_encode(text: str, parameters: CadenusParameters) -> TableReport: ...
def cadenus_decode(text: str, parameters: CadenusParameters) -> TableReport: ...
def swagman_encode(text: str, parameters: SwagmanParameters) -> TableReport: ...
def swagman_decode(text: str, parameters: SwagmanParameters) -> TableReport: ...
def nihilist_transposition_encode(
    text: str, parameters: NihilistTranspositionParameters
) -> TableReport: ...
def nihilist_transposition_decode(
    text: str, parameters: NihilistTranspositionParameters
) -> TableReport: ...
def ubchi_encode(text: str, parameters: UbchiParameters) -> UbchiReport: ...
def ubchi_decode(text: str, parameters: UbchiParameters) -> UbchiReport: ...
def cm_bifid_encode(text: str, parameters: CmBifidParameters) -> str: ...
def cm_bifid_decode(text: str, parameters: CmBifidParameters) -> str: ...
def vic_encode(text: str, parameters: VicEnglish2010Parameters) -> str: ...
def vic_decode(text: str, parameters: VicEnglish2010Parameters) -> str: ...

class StringCombinations(Iterator[str]):
    def __iter__(self) -> StringCombinations: ...
    def __next__(self) -> str: ...
    def __len__(self) -> int: ...
    def plan(self) -> dict[str, Any]: ...

def string_combinations(
    groups: list[list[str]], *, separator: str = "", max_results: int = 1000
) -> StringCombinations: ...
def clock_directions(
    time: str | None = None,
    *,
    hour_millidegrees: int | None = None,
    minute_millidegrees: int | None = None,
    zero_axis: str = "N",
    clockwise: bool = True,
    decode: bool = False,
) -> dict[str, Any]: ...
def semaphore_encode(text: str) -> str: ...
def semaphore_decode(text: str) -> str: ...

ImageTraversal = Literal[
    "row",
    "column",
    "diagonal",
    "zigzag",
    "spiral_cw",
    "spiral_ccw",
    "serpentine",
    "hilbert",
    "morton",
]

ImageProfileId = Literal[
    "image.resize",
    "image.warp",
    "image.color.convert",
    "image.quality.measure",
    "image.filter",
    "image.edge.response",
    "image.edge.canny",
    "image.mask.otsu",
    "image.mask.morphology",
    "image.mask.components",
    "image.mask.flood",
    "image.hough.lines",
    "image.template.match",
    "image.traversal.order",
    "image.traversal.permute",
    "image.png.scanlines",
    "image.gif.indices",
    "image.stereo.separate",
    "image.stereo.anaglyph",
    "image.hash.perceptual",
    "image.qr.encode",
    "image.barcode.scan",
    "image.barcode.decode",
]

def execute_image_profile(
    operation: ImageProfileId,
    inputs: dict[str, Any],
    parameters: dict[str, Any],
) -> dict[str, Image | bytes | dict[str, Any] | list[list[int]]]: ...

SignalProfileId = Literal[
    "audio.signal.fft",
    "audio.signal.dft",
    "audio.signal.stft",
    "audio.signal.hilbert",
    "audio.signal.dct",
    "audio.signal.haar",
    "audio.signal.goertzel",
    "audio.signal.peaks",
    "audio.signal.mid_side",
    "audio.signal.phase_invert",
    "audio.signal.resample",
    "audio.signal.features",
    "audio.signal.mel",
    "audio.signal.mfcc",
    "audio.signal.chroma",
    "midi.smf.parse",
    "midi.vlq.decode",
    "midi.vlq.encode",
    "midi.pitch.map",
    "midi.pitch.histogram",
    "midi.percussion.lookup",
    "midi.guitar.fret",
    "midi.time.convert",
    "audio.signal.bell202",
    "audio.signal.rtty",
    "audio.signal.sstv",
]

def execute_signal_profile(
    operation: SignalProfileId,
    inputs: dict[str, Any],
    parameters: dict[str, Any],
) -> dict[str, Any]: ...

LegacyProfileId = Literal[
    "binary.instruction.decode",
    "encoding.code_page.decode",
    "encoding.code_page.encode",
    "encoding.retro_text.decode",
    "encoding.retro_text.encode",
    "file.apple_dos.inspect",
    "file.atari_basic.inspect",
    "file.atari_st.inspect",
    "file.atr.inspect",
    "file.d64.inspect",
    "file.dos_layout.inspect",
    "file.escp.inspect",
    "file.fat.inspect",
    "file.linked_basic.decode",
    "file.linked_basic.encode",
    "file.load_segments.inspect",
    "file.tos_prg.inspect",
    "symbol.ita2.decode",
    "symbol.ita2.encode",
    "symbol.keyboard.decode",
    "symbol.punch_card.decode",
    "symbol.punch_card.encode",
]

def execute_legacy_profile(
    operation: LegacyProfileId,
    inputs: dict[str, Any],
    parameters: dict[str, Any],
) -> dict[str, Any]: ...
def image_pairs(
    images: list[Image],
    operation: str,
    *,
    max_pairs: int = 28,
    max_differences: int = 1000,
    plan_only: bool = False,
) -> dict[str, Any]: ...
def grid_factors(
    text: str, *, drop_whitespace: bool = False, max_candidates: int = 128
) -> dict[str, Any]: ...
def text_grid(
    text: str,
    width: int,
    *,
    drop_whitespace: bool = False,
    traversal: ImageTraversal = "row",
    colors: dict[str, list[int]] | None = None,
) -> dict[str, Any]: ...

class ProfileAlias(TypedDict):
    name: str
    usage: str

class ProfileSecurity(TypedDict):
    classification: Literal[
        "historical_cipher",
        "encoding",
        "unkeyed_digest",
        "legacy_digest",
        "checksum",
        "binary_transform",
        "private_material",
        "public_derivation",
        "puzzle_code",
    ]
    limitations: str
    private_input: bool
    private_output: bool
    sensitive_parameters: list[str]

class ProfileVariant(TypedDict):
    variant: str
    alphabet: str
    key: str
    key_advancement: str
    block_bits: int | None
    output_bits: int | None

class ProfileResourceBound(TypedDict):
    name: str
    maximum: int
    unit: str
    scope: Literal["core", "cli", "python", "pipeline"]

class DiscoveryMetadata(TypedDict):
    """Optional descriptive facts; not invocation/result schemas or permissions."""

    schema_version: Literal[1]
    canonical_name: str
    family: str
    aliases: list[ProfileAlias]
    security: ProfileSecurity
    profile: ProfileVariant
    resources: list[ProfileResourceBound]
    resource_notes: str
    rust_api: str
    python_api: str
    references: list[str]

def operations(
    category: str | None = None,
    *,
    include_metadata: bool = False,
    include_contracts: bool = False,
    max_output_bytes: int | None = None,
) -> list[dict[str, Any]]:
    """Sorted descriptors; opt in to metadata: DiscoveryMetadata where annotated.

    Legacy fields remain unchanged. pipeline is {"version": int} or None.
    Encoded output <=2 MiB, or <=4 MiB with include_contracts=True.
    Contract schemas use lossless wide-integer decimal strings.
    """
    ...

def describe_operation(
    id: str,
    *,
    include_metadata: bool = False,
    include_contracts: bool = False,
    max_output_bytes: int | None = None,
) -> dict[str, Any]:
    """Exact ID with optional metadata: DiscoveryMetadata; aliases are not IDs.

    Unknown IDs raise ValueError. Output budget semantics match operations().
    """
    ...

def base32_encode(data: bytes) -> str: ...
def base32_decode(text: str) -> bytes: ...
def base58check_encode(data: bytes, *, version: int) -> str: ...
def base58check_decode(text: str) -> dict[str, Any]:
    """Verified version, payload bytes and exact payload_hex; <=1421 text bytes."""
    ...

def base58_encode(data: bytes) -> str: ...
def base58_decode(text: str) -> bytes: ...
def base64_encode(data: bytes) -> str: ...
def base64_decode(text: str) -> bytes: ...
def hex_encode(data: bytes) -> str: ...
def hex_decode(text: str) -> bytes: ...
def caesar_encode(text: str, shift: int) -> str:
    """Rotate ASCII letters; shift must be in [-2147483648, 2147483647]."""
    ...

def caesar_decode(text: str, shift: int) -> str:
    """Invert Caesar encoding with the same signed 32-bit shift."""
    ...

def rot13(text: str) -> str: ...
def crc32(data: bytes) -> str: ...
def sha256(data: bytes) -> str: ...
def xor(data: bytes, key: bytes) -> bytes: ...
def file_signatures(data: bytes) -> list[dict[str, Any]]: ...
def inspect_file(path: str | PathLike[str]) -> dict[str, Any]: ...
def scan_file(
    path: str | PathLike[str],
    *,
    offset: int = 0,
    length: int | None = None,
    format: str | None = None,
    max_results: int = 1000,
) -> dict[str, Any]: ...
def extract_bytes(data: bytes, offset: int, length: int) -> bytes: ...
def extract_file_range(
    source: str | PathLike[str],
    destination: str | PathLike[str],
    offset: int,
    length: int,
) -> int: ...
def copy_file_range(
    source: str | PathLike[str], writer: BinaryIO, offset: int, length: int
) -> int: ...
def file_hex(
    path: str | PathLike[str],
    *,
    offset: int = 0,
    length: int | None = None,
    width: int = 16,
) -> list[dict[str, Any]]: ...
def file_strings(
    path: str | PathLike[str],
    *,
    offset: int = 0,
    length: int | None = None,
    min_length: int = 4,
    max_results: int = 1000,
) -> dict[str, Any]: ...
def compare_files(
    first: str | PathLike[str],
    second: str | PathLike[str],
    *,
    offset: int = 0,
    length: int | None = None,
    max_results: int = 1000,
) -> dict[str, Any]: ...
def inspect_exif(data: bytes) -> dict[str, Any]: ...
def file_exif(path: str | PathLike[str]) -> dict[str, Any]: ...
def appended_data(path: str | PathLike[str]) -> dict[str, Any]: ...
def validate_zip(data: bytes, *, offset: int = 0) -> dict[str, Any]:
    """Classic ZIP structure; payload CRCs and authenticity are not verified."""
    ...

def validate_zip_file(
    path: str | PathLike[str], *, offset: int = 0
) -> dict[str, Any]: ...
def carve_file(
    source: str | PathLike[str],
    destination: str | PathLike[str],
    offset: int,
    *,
    length: int | None = None,
    max_bytes: int = 16777216,
) -> dict[str, Any]:
    """Recover an exact range or validated candidate; never overwrite or unpack."""
    ...

def png_chunks(
    data: bytes, *, strict: bool = True, payload_budget: int = 0
) -> dict[str, Any]: ...

class Image:
    def autocorrelation(
        self,
        channel: str,
        lags: list[SpatialLag] | str,
        *,
        region: tuple[int, int, int, int],
        expand_palette: bool = False,
        limits: DiscreteLimits | None = None,
    ) -> SpatialReport: ...
    def to_csv(self) -> str: ...
    @staticmethod
    def from_csv(text: str) -> Image: ...
    def color_layers(
        self,
        colors: list[list[int]] | None = None,
        *,
        representation: str = "mask",
        expand_palette: bool = False,
        max_colors: int = 16,
        max_outputs: int = 16,
    ) -> dict[str, Any]: ...
    def qr(self, *, max_symbols: int = 8) -> dict[str, Any]: ...
    @staticmethod
    def inspect_layout(
        data: bytes,
        width: int,
        height: int,
        layout: str,
        *,
        row_stride: int | None = None,
        offset: int = 0,
    ) -> dict[str, Any]: ...
    def exact_colors(
        self,
        colors: list[list[int]],
        *,
        representation: str = "mask",
        expand_palette: bool = False,
    ) -> dict[str, Any]: ...
    @staticmethod
    def from_raw(
        data: bytes,
        width: int,
        height: int,
        layout: str,
        *,
        row_stride: int | None = None,
        offset: int = 0,
    ) -> Image: ...
    def provenance(self) -> dict[str, Any]: ...
    @staticmethod
    def decode(data: bytes) -> Image: ...
    @staticmethod
    def open(path: str | PathLike[str]) -> Image: ...
    @staticmethod
    def from_samples(
        width: int,
        height: int,
        model: str,
        samples: bytes,
        palette: list[list[int]] | None = None,
        transparency: bytes | None = None,
    ) -> Image: ...
    @property
    def width(self) -> int: ...
    @property
    def height(self) -> int: ...
    @property
    def samples(self) -> bytes: ...
    def info(self) -> dict[str, Any]: ...
    def exif(self) -> dict[str, Any] | None: ...
    def expand_palette(self) -> Image: ...
    def encode_png(self) -> bytes: ...
    def save_png(self, path: str | PathLike[str]) -> None: ...
    def pixel(self, x: int, y: int, *, expand_palette: bool = False) -> list[int]: ...
    def pixels(
        self,
        *,
        region: tuple[int, int, int, int] | None = None,
        channels: list[str] | None = None,
        expand_palette: bool = False,
        traversal: ImageTraversal = "row",
        start_corner: str = "top_left",
        reverse: bool = False,
    ) -> dict[str, Any]: ...
    def channel(
        self,
        channel: str,
        *,
        region: tuple[int, int, int, int] | None = None,
        expand_palette: bool = False,
    ) -> dict[str, Any]: ...
    def histogram(
        self,
        *,
        region: tuple[int, int, int, int] | None = None,
        channels: list[str] | None = None,
        max_colors: int = 1000,
        expand_palette: bool = False,
    ) -> dict[str, Any]: ...
    def compare(
        self,
        other: Image,
        *,
        region: tuple[int, int, int, int] | None = None,
        channels: list[str] | None = None,
        max_results: int = 1000,
        mask: bool = False,
    ) -> dict[str, Any]: ...
    def bitwise(self, other: Image, operation: str) -> Image: ...
    def rotate(self, degrees: int) -> Image: ...
    def mirror(self, axis: str) -> Image: ...
    def crop(self, region: tuple[int, int, int, int]) -> Image: ...
    def invert(
        self, *, channels: list[str] | None = None, expand_palette: bool = False
    ) -> Image: ...
    def reorder(
        self, channels: list[str], *, expand_palette: bool = False
    ) -> Image: ...
    def grayscale(self, *, expand_palette: bool = False) -> Image: ...
    def bit_plane(
        self,
        channel: str,
        bit: int,
        *,
        region: tuple[int, int, int, int] | None = None,
        expand_palette: bool = False,
        visualization: bool = False,
    ) -> dict[str, Any]: ...
    def lsb(
        self,
        *,
        region: tuple[int, int, int, int] | None = None,
        channels: list[str] | None = None,
        bits: list[int] = ...,
        traversal: ImageTraversal = "row",
        start_corner: str = "top_left",
        reverse: bool = False,
        bit_order: str = "msb",
        incomplete: str = "reject",
        expand_palette: bool = False,
    ) -> dict[str, Any]: ...

def a1z26_encode(text: str) -> str: ...
def a1z26_decode(text: str) -> str: ...
def and_bytes(data: bytes, key: bytes) -> bytes: ...
def or_bytes(data: bytes, key: bytes) -> bytes: ...
def not_bytes(data: bytes) -> bytes: ...
def reverse_bytes(data: bytes) -> bytes: ...
def shift_left(data: bytes, bits: int, *, unit_bytes: int = 1) -> bytes: ...
def shift_right(data: bytes, bits: int, *, unit_bytes: int = 1) -> bytes: ...
def compress_bytes(
    data: bytes,
    *,
    profile: Literal["deflate", "zlib", "gzip", "brotli", "zstd", "lzma_alone"],
    level: int | None = None,
) -> bytes: ...
def decompress_bytes(
    data: bytes,
    *,
    profile: Literal["deflate", "zlib", "gzip", "brotli", "zstd", "lzma_alone"],
) -> bytes: ...
def reverse_bits(data: bytes, *, unit_bytes: int) -> bytes: ...
def swap_endian(data: bytes, *, unit_bytes: int = 1) -> bytes: ...
def atbash(text: str) -> str: ...
def vigenere_encode(text: str, key: str) -> str: ...
def vigenere_decode(text: str, key: str) -> str: ...
def beaufort(text: str, key: str) -> str: ...
def affine_encode(text: str, a: int, b: int) -> str: ...
def affine_decode(text: str, a: int, b: int) -> str: ...

UNICODE_VERSION: tuple[int, int, int]
WORD_UNICODE_VERSION: tuple[int, int, int]

def select_text(text: str, selector: str) -> str: ...
def text_statistics(
    text: str,
    *,
    ngram_size: int = 1,
    normalization: str = "none",
    case: str = "preserve",
    filter: str = "all",
    max_results: int = 1000,
) -> dict[str, Any]: ...
def normalize_text(text: str, form: str) -> str: ...
def reverse_text(text: str) -> str: ...
def extract_characters(
    text: str,
    *,
    indices: list[int] | None = None,
    start: int | None = None,
    stride: int | None = None,
    stop: int | None = None,
) -> str: ...
def morse_encode(text: str) -> str: ...
def morse_decode(text: str) -> str: ...
def braille_encode(data: bytes) -> str: ...
def braille_decode(text: str) -> bytes: ...
def constant_digits(
    constant: str,
    *,
    start: int | None = None,
    count: int | None = None,
    indices: list[int] | None = None,
    max_digits: int = 256,
) -> dict[str, Any]:
    """Certified fractional digits; explicit prefix budget 1..4096, default 256."""
    ...

def digital_root(value: int, *, radix: int = 10) -> int:
    """Decimal digital root, using magnitude<=2^128-1; builtin int, no bool/float."""
    ...

def gcd(a: int, b: int) -> int:
    """Exact u64 GCD, (0,0)=0; builtin ints only, no bool/float."""
    ...

def extended_gcd(a: int, b: int) -> dict[str, int]:
    """Deterministic gcd/x/y satisfying a*x+b*y=gcd; exact Python ints."""
    ...

def mod_inverse(a: int, modulus: int) -> int:
    """Canonical u64 inverse; modulus>=2 and coprime inputs required."""
    ...

def mod_pow(base: int, exponent: int, modulus: int) -> int:
    """Exact u64 power; positive modulus, 0^0=1 mod modulus."""
    ...

def convert_base(text: str, from_base: int, to_base: int) -> str: ...
def inspect_wave(data: bytes) -> dict[str, Any]: ...
def inspect_wave_file(path: str | PathLike[str]) -> dict[str, Any]: ...
def wave_samples(
    data: bytes,
    *,
    channels: list[int] | None = None,
    start_frame: int = 0,
    frames: int | None = None,
    include_values: bool = False,
) -> dict[str, Any]: ...
def wave_file_samples(
    path: str | PathLike[str],
    *,
    channels: list[int] | None = None,
    start_frame: int = 0,
    frames: int | None = None,
    include_values: bool = False,
) -> dict[str, Any]: ...
def wave_envelope(
    data: bytes,
    *,
    channels: list[int] | None = None,
    start_frame: int = 0,
    frames: int | None = None,
    bucket_frames: int = 1024,
    max_buckets: int = 1000,
) -> dict[str, Any]: ...
def wave_file_envelope(
    path: str | PathLike[str],
    *,
    channels: list[int] | None = None,
    start_frame: int = 0,
    frames: int | None = None,
    bucket_frames: int = 1024,
    max_buckets: int = 1000,
) -> dict[str, Any]: ...
def utf8_encode(text: str) -> bytes: ...
def concat_text(left: str, right: str, separator: str = "") -> str: ...
def parse_json(document: str) -> Any: ...
def select_field(document: str, pointer: str = "") -> Any: ...
def json_text(document: str) -> str: ...
def parse_integer(text: str) -> int: ...
def maximum(values: list[int]) -> int: ...
def add_integers(left: int, right: int) -> int: ...
def image_dimensions(image: Image) -> dict[str, list[int]]: ...
def concat_bytes(left: bytes, right: bytes) -> bytes: ...
def utf8_decode(data: bytes) -> str: ...

class CancellationToken:
    def __init__(self) -> None: ...
    def cancel(self) -> None: ...
    @property
    def is_cancelled(self) -> bool: ...

def pipeline_adapters() -> dict[str, Any]:
    """Adapters declare pipeline kinds, version and the direct descriptor."""
    ...

def validate_pipeline(
    steps: list[PipelineStep],
    input_type: str,
    *,
    limits: dict[str, Any] | None = None,
) -> dict[str, Any]: ...
def execute_pipeline(
    steps: list[PipelineStep],
    input: bytes | str | dict[str, Any],
    *,
    limits: dict[str, Any] | None = None,
    capture: list[int] | None = None,
    cancellation: CancellationToken | None = None,
) -> PipelineExecution: ...
def validate_recipe(document: str) -> dict[str, Any]: ...
def execute_recipe(
    document: str,
    inputs: dict[str, bytes | str | dict[str, Any]],
    *,
    capture: list[int] | None = None,
    cancellation: CancellationToken | None = None,
) -> PipelineExecution: ...
def check_recipe(
    document: str,
    inputs: dict[str, bytes | str | dict[str, Any]],
    expected: bytes | str | dict[str, Any],
) -> RecipeCheck: ...
def triage_input(data: bytes, *, max_read_bytes: int = 12) -> dict[str, Any]: ...

class InvestigationSession:
    def __init__(self, data: bytes, *, identify: bool = False) -> None: ...
    @staticmethod
    def from_json(document: str) -> InvestigationSession: ...
    def run(
        self,
        data: bytes,
        definition: str,
        *,
        record_parameters: bool = False,
        retain_result: bool = False,
        cancellation: CancellationToken | None = None,
    ) -> int: ...
    def execute_pipeline(
        self,
        data: bytes,
        steps: list[PipelineStep],
        *,
        record_parameters: bool = False,
        retain_result: bool = False,
        cancellation: CancellationToken | None = None,
    ) -> int: ...
    def add_hypothesis(self, text: str, findings: list[int] | None = None) -> int: ...
    def redact_parameters(self, run_id: int) -> None: ...
    def discard_result(self, run_id: int) -> None: ...
    def to_json(
        self,
        *,
        include_results: list[int] | None = None,
        include_parameters: list[int] | None = None,
        include_hypotheses: bool = False,
    ) -> str: ...
    def report(self) -> str: ...
    def replay(
        self, data: bytes, *, cancellation: CancellationToken | None = None
    ) -> InvestigationSession: ...

def plan_investigation(
    input_size: int, profile_json: str | None = None
) -> dict[str, Any]: ...
def investigate(
    data: bytes,
    profile_json: str | None = None,
    *,
    cancellation: CancellationToken | None = None,
) -> dict[str, Any]: ...
def book_decode(
    source: str,
    coordinates: str,
    *,
    scheme: str = "word_character",
    index_base: int = 1,
) -> str: ...
def sha512(data: bytes) -> str: ...
def sha1(data: bytes) -> str: ...
def md5(data: bytes) -> str: ...
def crc32c(data: bytes) -> str: ...
def crc16_ibm3740(data: bytes) -> str: ...
def wave_spectrum(
    data: bytes,
    *,
    channels: list[int] | None = None,
    start_frame: int = 0,
    fft_size: int = 1024,
    window: str = "hann",
) -> dict[str, Any]: ...
def wave_spectrogram(
    data: bytes,
    *,
    channels: list[int] | None = None,
    start_frame: int = 0,
    frames: int | None = None,
    fft_size: int = 1024,
    hop_size: int = 512,
    window: str = "hann",
    final_window: str = "drop",
) -> dict[str, Any]: ...
def wave_bits(
    data: bytes,
    *,
    channels: list[int] | None = None,
    start_frame: int = 0,
    frames: int | None = None,
    bits: list[int] = ...,
    reverse_frames: bool = False,
    bit_order: str = "msb",
    incomplete: str = "reject",
) -> dict[str, Any]: ...
def reverse_wave(
    data: bytes,
    *,
    channels: list[int] | None = None,
    start_frame: int = 0,
    frames: int | None = None,
) -> bytes: ...
def detect_dtmf(
    data: bytes,
    *,
    channels: list[int] | None = None,
    start_frame: int = 0,
    frames: int | None = None,
    window_ms: int = 40,
    min_tone_ms: int = 80,
    min_gap_ms: int = 40,
    min_level_dbfs: int = -40,
    dominance_db: int = 6,
    max_twist_db: int = 8,
    purity_percent: int = 75,
) -> dict[str, Any]: ...
def detect_morse_intervals(
    data: bytes,
    *,
    frequency_hz: int,
    channels: list[int] | None = None,
    start_frame: int = 0,
    frames: int | None = None,
    window_ms: int = 10,
    min_level_dbfs: int = -40,
    purity_percent: int = 80,
) -> dict[str, Any]: ...
def transcribe_morse(
    intervals: list[dict[str, Any]],
    *,
    sample_rate: int,
    unit_ms: int,
    tolerance_percent: int = 20,
) -> dict[str, Any]: ...
def inspect_audio_metadata(data: bytes) -> dict[str, Any]: ...
def inspect_video(data: bytes) -> dict[str, Any]: ...
def inspect_html(document: str) -> dict[str, Any]: ...
def inspect_har(document: str) -> dict[str, Any]: ...
def extract_html_asset(
    document: str, index: int, *, selector: str = "inline"
) -> dict[str, Any]: ...
def extract_har_asset(document: str, index: int) -> dict[str, Any]: ...
def extract_video_frames(
    data: bytes, track_id: int, indexes: list[int]
) -> list[dict[str, Any]]: ...
def compare_video_frames(
    data: bytes,
    track_id: int,
    pairs: list[tuple[int, int]],
    *,
    channels: list[str] | None = None,
    max_results: int = 1000,
) -> dict[str, Any]: ...
def extract_video_audio(data: bytes, track_id: int) -> dict[str, Any]: ...
def validate_wif(text: str, *, expected_network: str | None = None) -> dict[str, Any]:
    """Safe structural metadata only; no secret or derived fingerprint."""
    ...

def validate_private_scalar(
    data: bytes | str, *, format: str = "raw"
) -> dict[str, Any]:
    """Validate exact raw32 or hex64 secp256k1 material without private export."""
    ...

def ripemd160(data: bytes) -> str: ...
def derive_bitcoin_address(
    data: bytes | str, *, network: str, compressed: bool, format: str = "raw"
) -> dict[str, Any]:
    """Public SEC1/P2PKH only; WIF network and encoding intent must agree."""
    ...

def export_private_key(
    data: bytes | str,
    *,
    output: str,
    format: str = "raw",
    network: str | None = None,
    compressed: bool | None = None,
) -> bytes | str:
    """Explicit private export; returned plaintext stays caller-owned."""
    ...

def sha224(data: bytes) -> str: ...
def sha384(data: bytes) -> str: ...
def sha512_224(data: bytes) -> str: ...
def sha512_256(data: bytes) -> str: ...
def sha3_224(data: bytes) -> str: ...
def sha3_256(data: bytes) -> str: ...
def sha3_384(data: bytes) -> str: ...
def sha3_512(data: bytes) -> str: ...
def keccak224(data: bytes) -> str: ...
def keccak384(data: bytes) -> str: ...
def keccak512(data: bytes) -> str: ...
def ripemd128(data: bytes) -> str: ...
def ripemd256(data: bytes) -> str: ...
def ripemd320(data: bytes) -> str: ...
def blake2b512(data: bytes) -> str: ...
def blake2s256(data: bytes) -> str: ...
def blake3(data: bytes) -> str: ...
def md4(data: bytes) -> str: ...
def whirlpool(data: bytes) -> str: ...
def crc8_smbus(data: bytes) -> str: ...
def crc16_arc(data: bytes) -> str: ...
def crc64_ecma182(data: bytes) -> str: ...
def adler32(data: bytes) -> str: ...
def fletcher16(data: bytes) -> str: ...
def fletcher32(data: bytes) -> str: ...
def binary_encode(data: bytes) -> str: ...
def binary_decode(text: str) -> bytes: ...
def octal_encode(data: bytes) -> str: ...
def octal_decode(text: str) -> bytes: ...
def base36_encode(data: bytes) -> str: ...
def base36_decode(text: str) -> bytes: ...
def base62_encode(data: bytes) -> str: ...
def base62_decode(text: str) -> bytes: ...
def ascii85_encode(data: bytes) -> str: ...
def ascii85_decode(text: str) -> bytes: ...
def ascii85_bare_encode(data: bytes) -> str: ...
def ascii85_bare_decode(text: str) -> bytes: ...
def base91_encode(data: bytes) -> str: ...
def base91_decode(text: str) -> bytes: ...
def base92_encode(data: bytes) -> str: ...
def base92_decode(text: str) -> bytes: ...
def url_component_encode(data: bytes) -> str: ...
def url_component_decode(text: str) -> bytes: ...

class JpegCoefficientReport(TypedDict):
    width: int
    height: int
    component_id: int
    block_columns: int
    block_rows: int
    start_bit: int
    candidate_bits: int
    bit_count: int

class JpegCoefficientExtraction(TypedDict):
    bits: bytes
    report: JpegCoefficientReport

def image_jpeg_coefficients(
    data: bytes,
    *,
    profile: Literal["baseline_ac_parity"],
    component_id: int,
    start_bit: int,
    max_bits: int,
) -> JpegCoefficientExtraction: ...
def ascii_encode(text: str) -> bytes: ...
def ascii_decode(data: bytes) -> str: ...
def utf16_encode(
    text: str,
    *,
    byte_order: Literal["le", "be"],
    bom: Literal["require", "forbid", "strip", "preserve"],
) -> bytes: ...
def utf16_decode(
    data: bytes,
    *,
    byte_order: Literal["le", "be"],
    bom: Literal["require", "forbid", "strip", "preserve"],
) -> str: ...
def json_escape_encode(text: str, *, ascii_only: bool = True) -> str: ...
def json_escape_decode(text: str) -> str: ...
def html_entity_encode(text: str) -> str: ...
def html_entity_decode(text: str) -> str: ...
def kdf_pbkdf2(
    password: bytes,
    salt: bytes,
    *,
    profile: Literal["sha256", "sha512"],
    iterations: int,
    output_bytes: int,
) -> bytes: ...
def kdf_hkdf(
    ikm: bytes,
    salt: bytes,
    info: bytes,
    *,
    profile: Literal["sha256", "sha512"],
    output_bytes: int,
) -> bytes: ...
def kdf_scrypt(
    password: bytes, salt: bytes, *, n: int, r: int, p: int, output_bytes: int
) -> bytes: ...
def kdf_argon2id(
    password: bytes,
    salt: bytes,
    *,
    memory_kib: int,
    iterations: int,
    lanes: int,
    output_bytes: int,
) -> bytes: ...
def kdf_evp_bytes_to_key(
    password: bytes,
    salt: bytes,
    *,
    digest: Literal["md5", "sha256"],
    count: int,
    key_bytes: int,
    iv_bytes: int,
) -> tuple[bytes, bytes]: ...
def keccak256(data: bytes) -> str:
    """Ethereum Keccak-256, distinct from SHA3-256; <=16 MiB exact bytes."""
    ...

def derive_ethereum_address(
    data: bytes | str, *, format: str = "raw", checksum: str = "eip55"
) -> dict[str, Any]:
    """Public x||y/address only; exact raw32/hex64 scalar, lowercase or EIP-55."""
    ...

class CandidateValidation(Iterator[dict[str, Any]]):
    """Bounded native iterator; progress.complete stays false until consumed."""
    def __iter__(self) -> CandidateValidation: ...
    def __next__(self) -> dict[str, Any]: ...
    def __len__(self) -> int: ...
    def plan(self) -> dict[str, Any]: ...
    def progress(self) -> dict[str, Any]: ...

def validate_key_candidates(
    candidates: list[dict[str, str]],
    *,
    derive: str | None = None,
    network: str | None = None,
    compressed: bool | None = None,
    checksum: str | None = None,
) -> CandidateValidation:
    """WIF/hex64 validation only by default; public derivation requires opt-in."""
    ...

class MaskedSelector(TypedDict, total=False):
    kind: Literal["indices", "every_nth", "fibonacci"]
    indices: list[int]
    n: int
    exclude: list[int]

class MaskedTransformation(TypedDict, total=False):
    kind: Literal["atbash", "caesar", "rot13", "identity"]
    shift: int

class MaskedOverride(TypedDict):
    position: int
    replacement: str

class AppliedMaskedOverride(MaskedOverride):
    previous: str

class MaskedConfig(TypedDict):
    index_base: int
    selector: MaskedSelector
    selected: MaskedTransformation
    otherwise: MaskedTransformation
    overrides: list[MaskedOverride]

class MaskedReport(TypedDict):
    original_input: str
    config: MaskedConfig
    selected_positions: list[int]
    deterministic_text: str
    overrides: list[AppliedMaskedOverride]
    final_text: str

def transform_masked(
    text: str,
    *,
    selector: Literal["indices", "every_nth", "fibonacci"],
    selected: Literal["atbash", "caesar", "rot13", "identity"],
    indices: list[int] | None = None,
    nth: int | None = None,
    exclude: list[int] | None = None,
    index_base: int = 0,
    selected_shift: int | None = None,
    otherwise: Literal["atbash", "caesar", "rot13", "identity"] = "identity",
    otherwise_shift: int | None = None,
    overrides: list[tuple[int, str]] | None = None,
) -> MaskedReport:
    """Every scalar counts; return deterministic text and explicit override audit."""
    ...

class PipelineMaskedAudits(TypedDict, total=False):
    masked_audits: dict[int, MaskedReport]

class PipelineExecution(PipelineMaskedAudits):
    output: Any
    output_type: str
    intermediates: dict[int, Any]
    work_bytes_upper_bound: int

class RecipeCheck(PipelineMaskedAudits):
    passed: bool
    format_version: int
    engine_api: int
    engine_version: str

class UnsignedListParameter(TypedDict):
    unsigned_list: list[int]

class TextListParameter(TypedDict):
    text_list: list[str]

class BytesParameter(TypedDict):
    base64: str

class PipelineStepHeader(TypedDict):
    operation: str
    version: int

class PipelineStep(PipelineStepHeader, total=False):
    parameters: dict[
        str,
        int | bool | str | BytesParameter | UnsignedListParameter | TextListParameter,
    ]

# Explicit puzzle alphabets and physical/scalar mappings. No pipeline adapters.
def bacon_encode(text: str, variant: str, *, notation: str = "ab") -> str: ...
def bacon_decode(text: str, variant: str, *, notation: str = "ab") -> str: ...
def polybius_encode(
    text: str,
    *,
    preset: str | None = None,
    alphabet: str | None = None,
    side: int | None = None,
    aliases: list[tuple[str, str]] | None = None,
    index_base: int = 1,
) -> list[list[int] | None]: ...
def polybius_decode(
    tokens: list[list[int] | tuple[int, int] | None],
    *,
    preset: str | None = None,
    alphabet: str | None = None,
    side: int | None = None,
    aliases: list[tuple[str, str]] | None = None,
    index_base: int = 1,
) -> str: ...
def keyboard_remap(
    text: str,
    source: str | dict,
    target: str | dict,
    *,
    unmapped: str = "preserve",
) -> str: ...
def keypad_encode(text: str, mode: str, *, mapping: dict | None = None) -> str: ...
def keypad_decode(text: str, mode: str, *, mapping: dict | None = None) -> dict: ...
def map_character_classes(
    text: str,
    *,
    y: str | None = None,
    unmapped: str = "error",
    definition: dict | None = None,
) -> dict: ...
def convert_alphabet(
    text: str, source_alphabet: str, target_alphabet: str, from_base: int, to_base: int
) -> str: ...
def keyed_skip(
    text: str, steps: list[int], count: int, *, options: dict | None = None
) -> dict: ...
def josephus_extract(
    text: str,
    steps: list[int],
    *,
    count: int | None = None,
    options: dict | None = None,
) -> dict: ...
def extract_word_characters(
    text: str,
    *,
    positions: list[int] | None = None,
    per_word: list[list[int]] | None = None,
    index_base: int = 1,
    short_word: str = "error",
) -> dict: ...
def word_lengths(text: str) -> list[dict]: ...
def text_codepoints(text: str, *, format: str = "decimal") -> list[dict]: ...
def word_values(
    text: str,
    *,
    table: list[tuple[str, int]] | None = None,
    unmapped: str = "error",
    sums: bool = False,
    max_sum: int = 18446744073709551615,
) -> list[dict]: ...
def inspect_unicode(text: str, *, options: dict | None = None) -> dict: ...
def compare_unicode(
    left: str, right: str, *, normalization: str = "none", options: dict | None = None
) -> dict: ...
def rotate_left(data: bytes, count: int, *, unit_bytes: int | None = None) -> bytes: ...
def rotate_right(
    data: bytes, count: int, *, unit_bytes: int | None = None
) -> bytes: ...
def xor_exact(data: bytes, key: bytes) -> bytes: ...
def add_wrapping(
    data: bytes, key: bytes, *, unit_bytes: int | None = None
) -> bytes: ...
def sub_wrapping(
    data: bytes, key: bytes, *, unit_bytes: int | None = None
) -> bytes: ...

class BrainfuckOptions(TypedDict, total=False):
    cell_bits: Literal[8, 16, 32]
    eof: Literal["error", "zero", "unchanged"]

class BrainfuckLimits(TypedDict, total=False):
    max_instructions: int
    max_output_bytes: int
    max_memory_bytes: int

class BrainfuckDiagnostics(TypedDict, total=False):
    tape_start: int
    tape_len: int
    max_trace_records: int
    max_trace_bytes: int
    max_report_bytes: int

class BrainfuckComparisonWidths(TypedDict):
    widths: list[Literal[8, 16, 32]]

class BrainfuckComparisonOptions(BrainfuckComparisonWidths, total=False):
    eof: Literal["error", "zero", "unchanged"]

class BrainfuckCell(TypedDict):
    index: int
    value: int

class BrainfuckTraceRecord(TypedDict):
    instruction: int
    source_offset: int
    command: str
    pointer_before: int
    pointer_after: int
    cell_before: int
    cell_after: int
    output_byte: int | None
    input_consumed: bool

class BrainfuckReport(TypedDict):
    completed: bool
    budget_scope: Literal["per_run", "aggregate", "both"] | None
    overflow_policy: Literal["wrapping"]
    tape_cells: int
    stop_reason: Literal[
        "completed",
        "instruction_limit",
        "output_limit",
        "input_exhausted",
        "pointer_out_of_bounds",
    ]
    error: dict[str, Any] | None
    options: BrainfuckOptions
    limits: BrainfuckLimits
    diagnostics: BrainfuckDiagnostics
    instructions: int
    input_consumed: int
    final_pointer: int
    tape: list[BrainfuckCell]
    output: bytes
    trace: list[BrainfuckTraceRecord]
    trace_complete: bool
    memory_bytes_upper_bound: int
    report_bytes_upper_bound: int

class BrainfuckComparison(TypedDict):
    runs: list[BrainfuckReport]
    all_completed: bool
    equal_completed_outputs: bool | None
    limits: BrainfuckLimits
    per_run_limits: BrainfuckLimits
    instructions: int
    output_bytes: int
    memory_bytes_upper_bound: int

def brainfuck_execute(
    source: str,
    input: bytes = b"",
    *,
    options: BrainfuckOptions | None = None,
    limits: BrainfuckLimits | None = None,
) -> bytes: ...
def brainfuck_report(
    source: str,
    input: bytes = b"",
    *,
    options: BrainfuckOptions | None = None,
    limits: BrainfuckLimits | None = None,
    diagnostics: BrainfuckDiagnostics | None = None,
) -> BrainfuckReport: ...
def brainfuck_compare(
    source: str,
    input: bytes = b"",
    *,
    options: BrainfuckComparisonOptions,
    limits: BrainfuckLimits | None = None,
    aggregate: BrainfuckLimits | None = None,
) -> BrainfuckComparison: ...

class CountLimits(TypedDict, total=False):
    max_work: int
    max_report_bytes: int

class PascalLimits(TypedDict, total=False):
    max_work: int
    max_output_bytes: int

class MultisetProfile(TypedDict, total=False):
    normalization: Literal["none", "NFC", "NFD", "NFKC", "NFKD"]
    case: Literal["preserve", "ascii_lower"]
    filter: Literal["all", "ascii_letters"]

class DiscreteLimits(TypedDict, total=False):
    max_work: int
    max_memory_bytes: int
    max_report_bytes: int

class ScalarCount(TypedDict):
    scalar: str
    count: int

class MultisetReport(TypedDict):
    profile: MultisetProfile
    normalization_unicode_version: list[int]
    equal: bool
    contains: bool
    source: list[ScalarCount]
    requested: list[ScalarCount]
    residual: list[ScalarCount]
    deficits: list[ScalarCount]
    work: int
    memory_bytes_upper_bound: int
    report_bytes_upper_bound: int

class BooleanLimits(DiscreteLimits, total=False):
    max_rows: int

class BooleanModelRequired(TypedDict):
    variables: list[str]
    formula: dict[str, Any]

class BooleanModel(BooleanModelRequired, total=False):
    other: dict[str, Any] | None

class BooleanBinding(TypedDict):
    name: str
    value: bool

class DiscreteReportBounds(TypedDict):
    work: int
    memory_bytes_upper_bound: int
    report_bytes_upper_bound: int

class BooleanEvaluation(DiscreteReportBounds):
    value: bool
    other_value: bool | None

class BooleanTruthRow(TypedDict):
    assignment: list[BooleanBinding]
    value: bool
    other_value: bool | None

class BooleanRelationship(TypedDict):
    implies: bool
    equivalent: bool
    implication_counterexample: list[BooleanBinding] | None
    equivalence_counterexample: list[BooleanBinding] | None

class BooleanAnalysis(DiscreteReportBounds):
    variables: list[str]
    assignments: int
    true_count: int
    false_count: int
    satisfiable: bool
    tautology: bool
    first_satisfying: list[BooleanBinding] | None
    first_falsifying: list[BooleanBinding] | None
    relationship: BooleanRelationship | None
    rows: list[BooleanTruthRow]
    listing_complete: bool

# JSON input uses the literal key "from", which is a Python keyword; dict literals
# express it directly. Functional TypedDict preserves the actual transport key.
GraphEdge = TypedDict("GraphEdge", {"id": str, "from": str, "to": str})

class GraphDefinition(TypedDict):
    vertices: list[str]
    directed: bool
    edges: list[GraphEdge]

class GraphPath(TypedDict):
    vertices: list[str]
    edges: list[str]

class GraphComponents(DiscreteReportBounds):
    result: list[list[str]]

class GraphPathReport(DiscreteReportBounds):
    result: GraphPath | None

class EulerResult(TypedDict):
    exists: bool
    circuit: bool
    path: GraphPath | None
    reason: str | None

class GraphEulerReport(DiscreteReportBounds):
    result: EulerResult

def permutations(n: int, k: int, *, limits: CountLimits | None = None) -> int: ...
def binomial(n: int, k: int, *, limits: CountLimits | None = None) -> int: ...
def multinomial(groups: list[int], *, limits: CountLimits | None = None) -> int: ...
def pascal_triangle(
    rows: int, *, limits: PascalLimits | None = None
) -> list[list[int]]: ...
def multiset_compare(
    source: str,
    requested: str,
    *,
    profile: MultisetProfile | None = None,
    limits: DiscreteLimits | None = None,
) -> MultisetReport: ...
def multiset_subtract(
    source: str,
    requested: str,
    *,
    profile: MultisetProfile | None = None,
    limits: DiscreteLimits | None = None,
) -> MultisetReport: ...
def boolean_evaluate(
    model: BooleanModel | str,
    assignment: list[BooleanBinding] | str,
    *,
    limits: BooleanLimits | None = None,
) -> BooleanEvaluation: ...
def boolean_analyze(
    model: BooleanModel | str, *, limits: BooleanLimits | None = None
) -> BooleanAnalysis: ...
def graph_components(
    graph: GraphDefinition | str, *, limits: DiscreteLimits | None = None
) -> GraphComponents: ...
def graph_shortest_path(
    graph: GraphDefinition | str,
    source: str,
    target: str,
    *,
    limits: DiscreteLimits | None = None,
) -> GraphPathReport: ...
def graph_cycle(
    graph: GraphDefinition | str, *, limits: DiscreteLimits | None = None
) -> GraphPathReport: ...
def graph_euler_trail(
    graph: GraphDefinition | str,
    *,
    start: str | None = None,
    limits: DiscreteLimits | None = None,
) -> GraphEulerReport: ...

class AnagramOptions(DiscreteLimits, total=False):
    max_words: int
    reuse: bool
    max_results: int

class DictionaryEntry(TypedDict):
    text: str
    aliases: list[int]

class AnagramReport(DiscreteReportBounds):
    profile: MultisetProfile
    normalization_unicode_version: list[int]
    options: AnagramOptions
    dictionary: list[DictionaryEntry]
    solutions: list[list[int]]
    complete: bool
    stop_reason: Literal["work_limit", "result_limit"] | None
    nodes: int

class LadderProfile(TypedDict, total=False):
    normalization: Literal["none", "NFC", "NFD", "NFKC", "NFKD"]
    case: Literal["preserve", "ascii_lower"]

class LadderFailure(TypedDict):
    position: int
    step: int | None
    reason: Literal["not_in_dictionary", "not_one_substitution"]

class LadderReport(DiscreteReportBounds):
    profile: MultisetProfile
    normalization_unicode_version: list[int]
    dictionary: list[DictionaryEntry]
    path: list[int] | None
    valid: bool
    failure: LadderFailure | None
    status: Literal["valid", "invalid", "found", "no_path"]
    complete: bool
    edge_count: int

class ExactFraction(TypedDict):
    numerator: int
    denominator: int

class SignedFraction(ExactFraction):
    negative: bool

class FiniteOutcomeRequired(TypedDict):
    id: str
    weight: int | str

class FiniteOutcome(FiniteOutcomeRequired, total=False):
    value: int | None

class FiniteModelRequired(TypedDict):
    outcomes: list[FiniteOutcome]
    event_a: list[str]

class FiniteModel(FiniteModelRequired, total=False):
    event_b: list[str] | None

class OutcomeProbability(TypedDict):
    id: str
    probability: ExactFraction

class FiniteReport(DiscreteReportBounds):
    assumptions: FiniteModel
    total_mass: int
    outcomes: list[OutcomeProbability]
    probability_a: ExactFraction
    probability_b: ExactFraction | None
    intersection: ExactFraction | None
    conditional_a_given_b: ExactFraction | None
    posterior: list[OutcomeProbability] | None
    expected_value: SignedFraction | None

class DieFace(TypedDict):
    value: int
    weight: int | str

class DiceModel(TypedDict):
    dice: list[list[DieFace]]

class DicePair(TypedDict):
    left: DiceModel
    right: DiceModel

class DistributionPoint(TypedDict):
    value: int
    mass: int
    probability: ExactFraction

class DiceSumReport(DiscreteReportBounds):
    assumptions: DiceModel
    independence: str
    distribution: list[DistributionPoint]
    total_mass: int
    expected_value: SignedFraction

class DiceComparison(DiscreteReportBounds):
    assumptions: DicePair
    independence: str
    win: ExactFraction
    tie: ExactFraction
    loss: ExactFraction
    win_mass: int
    tie_mass: int
    loss_mass: int
    total_mass: int

class SpatialLag(TypedDict):
    dx: int
    dy: int

class ImageRegion(TypedDict):
    x: int
    y: int
    width: int
    height: int

class SpatialMeasurement(TypedDict):
    lag: SpatialLag
    source_overlap: ImageRegion
    target_overlap: ImageRegion
    count: int
    sum_x: int
    sum_y: int
    sum_x_squared: int
    sum_y_squared: int
    sum_xy: int
    squared_difference: int
    population_covariance: float
    correlation: float | None

class SpatialReport(DiscreteReportBounds):
    region: ImageRegion
    channel: str
    representation: str
    source_format: str
    measurements: list[SpatialMeasurement]

def anagram_search(
    source: str,
    dictionary: list[str] | str,
    *,
    profile: MultisetProfile | None = None,
    options: AnagramOptions | None = None,
) -> AnagramReport: ...
def word_ladder_validate(
    dictionary: list[str] | str,
    path: list[str] | str,
    *,
    profile: LadderProfile | None = None,
    limits: DiscreteLimits | None = None,
) -> LadderReport: ...
def word_ladder_shortest(
    dictionary: list[str] | str,
    start: str,
    end: str,
    *,
    profile: LadderProfile | None = None,
    limits: DiscreteLimits | None = None,
) -> LadderReport: ...
def finite_probability(
    model: FiniteModel | str, *, limits: DiscreteLimits | None = None
) -> FiniteReport: ...
def dice_sum(
    model: DiceModel | str, *, limits: DiscreteLimits | None = None
) -> DiceSumReport: ...
def dice_compare(
    model: DicePair | str, *, limits: DiscreteLimits | None = None
) -> DiceComparison: ...

class HomophonicEntry(TypedDict):
    symbol: str
    tokens: list[str]

class HomophonicDefinition(TypedDict):
    ascii_uppercase: bool
    entries: list[HomophonicEntry]

class HomophonicCounter(TypedDict):
    symbol: str
    index: int

DigitAlias = TypedDict("DigitAlias", {"from": str, "to": str})

class DigitDefinitionRequired(TypedDict):
    digits: str
    prefixes: str
    alphabet: str

class DigitDefinition(DigitDefinitionRequired, total=False):
    aliases: list[DigitAlias]
    digit_escape: str | None

class GrandpreDefinition(TypedDict):
    rows: list[str]
    row_labels: str
    column_labels: str

def substitution_encode(
    text: str,
    source: str,
    *,
    target: str | None = None,
    keyword: str | None = None,
    unmapped: Literal["reject", "preserve"] = "reject",
) -> str: ...
def substitution_decode(
    text: str,
    source: str,
    *,
    target: str | None = None,
    keyword: str | None = None,
    unmapped: Literal["reject", "preserve"] = "reject",
) -> str: ...
def rot5(text: str) -> str: ...
def rot18(text: str) -> str: ...
def rot47(text: str) -> str: ...
def rot8000(text: str) -> str: ...
def homophonic_encode(
    text: str,
    definition: HomophonicDefinition,
    *,
    counters: list[HomophonicCounter] | None = None,
) -> list[str]: ...
def homophonic_decode(tokens: list[str], definition: HomophonicDefinition) -> str: ...
def straddling_encode(text: str, definition: DigitDefinition) -> str: ...
def straddling_decode(text: str, definition: DigitDefinition) -> str: ...
def monome_dinome_encode(text: str, definition: DigitDefinition) -> str: ...
def monome_dinome_decode(text: str, definition: DigitDefinition) -> str: ...
def tridigital_encode(text: str, definition: DigitDefinition) -> str: ...
def tridigital_decode(text: str, definition: DigitDefinition) -> list[list[str]]: ...
def grandpre_encode(
    text: str, definition: GrandpreDefinition
) -> list[list[int] | None]: ...
def grandpre_decode(
    tokens: list[list[int] | None], definition: GrandpreDefinition
) -> str: ...

# Exact Core historical profiles; bounds and canonicalization: docs/ciphers.md.
class HillPadding(TypedDict):
    symbol: str
    count: int

class PolyKeyParameters(TypedDict):
    key: str

class PolyInterruptedKeyParameters(TypedDict):
    key: str
    resets: list[int]

class PolyProgressiveKeyParameters(TypedDict):
    key: str
    increment: int

class PolyVigenereMultiplicativeParameters(TypedDict):
    key: str
    multiplier: int

def interrupted_key_encode(
    text: str, parameters: PolyInterruptedKeyParameters
) -> str: ...
def interrupted_key_decode(
    text: str, parameters: PolyInterruptedKeyParameters
) -> str: ...
def progressive_key_encode(
    text: str, parameters: PolyProgressiveKeyParameters
) -> str: ...
def progressive_key_decode(
    text: str, parameters: PolyProgressiveKeyParameters
) -> str: ...
def vigenere_multiplicative_encode(
    text: str, parameters: PolyVigenereMultiplicativeParameters
) -> str: ...
def vigenere_multiplicative_decode(
    text: str, parameters: PolyVigenereMultiplicativeParameters
) -> str: ...

class PolyGronsfeldParameters(TypedDict):
    key: str

class PolyTrithemiusParameters(TypedDict):
    start: int
    step: int

class PolyAutokeyParameters(TypedDict):
    seed: str
    feedback: Literal["plaintext", "ciphertext"]

class PolyRunningKeyParameters(TypedDict):
    key: str

class PolyGromarkParameters(TypedDict):
    alphabet: str
    primer: str

class PolyPeriodicGromarkParameters(TypedDict):
    keyword: str
    period: int

class PolySolitaireParameters(TypedDict):
    deck: list[int]
    passphrase: NotRequired[str]
    max_steps: NotRequired[int]

class PolyCondiParameters(TypedDict):
    alphabet: str
    shift: int

class PolyRagbabyParameters(TypedDict):
    alphabet: str
    merge_aliases: bool

class PolyChaocipherParameters(TypedDict):
    left: str
    right: str

class PolyNicodemusParameters(TypedDict):
    key: str
    depth: NotRequired[int]

class PolyQuagmireParameters(TypedDict):
    profile: Literal["i", "ii", "iii", "iv"]
    plain_alphabet: str
    cipher_alphabet: str
    indicator: str
    key: str

class PolyPhillipsParameters(TypedDict):
    square: str
    profile: Literal["rows", "columns", "rows_columns"]

class PolySquaresParameters(TypedDict):
    first: str
    second: str

class PolyPlayfairParameters(TypedDict):
    square: str
    filler: NotRequired[str]
    alternate: NotRequired[str]

class PolySeriatedPlayfairParameters(TypedDict):
    square: str
    period: int
    filler: NotRequired[str]
    alternate: NotRequired[str]

class PolyTriSquareParameters(TypedDict):
    first: str
    second: str
    middle: str
    rows: NotRequired[list[int]]
    columns: NotRequired[list[int]]

class PolyDigrafidParameters(TypedDict):
    horizontal: str
    vertical: str
    extra: str
    period: int
    padding: NotRequired[str | None]

class PolyHillParameters(TypedDict):
    alphabet: str
    dimension: int
    matrix: list[int]
    padding: NotRequired[HillPadding | None]

class PolyPreparedResult(TypedDict):
    text: str
    prepared: str
    fillers: list[int]

class PolyHillResult(TypedDict):
    text: str
    padding_count: int

class PolyDigrafidResult(TypedDict):
    text: str
    prepared: str
    padding_count: int

def gronsfeld_encode(text: str, parameters: PolyGronsfeldParameters) -> str: ...
def gronsfeld_decode(text: str, parameters: PolyGronsfeldParameters) -> str: ...
def trithemius_encode(text: str, parameters: PolyTrithemiusParameters) -> str: ...
def trithemius_decode(text: str, parameters: PolyTrithemiusParameters) -> str: ...
def autokey_encode(text: str, parameters: PolyAutokeyParameters) -> str: ...
def autokey_decode(text: str, parameters: PolyAutokeyParameters) -> str: ...
def running_key_encode(text: str, parameters: PolyRunningKeyParameters) -> str: ...
def running_key_decode(text: str, parameters: PolyRunningKeyParameters) -> str: ...
def porta(text: str, parameters: PolyKeyParameters) -> str: ...

class BellasoParameters(TypedDict):
    key: str
    unmapped: NotRequired[Literal["reject", "preserve"]]

def bellaso(text: str, parameters: BellasoParameters) -> str: ...
def gromark_encode(text: str, parameters: PolyGromarkParameters) -> str: ...
def gromark_decode(text: str, parameters: PolyGromarkParameters) -> str: ...
def periodic_gromark_encode(
    text: str, parameters: PolyPeriodicGromarkParameters
) -> str: ...
def periodic_gromark_decode(
    text: str, parameters: PolyPeriodicGromarkParameters
) -> str: ...
def solitaire_encode(text: str, parameters: PolySolitaireParameters) -> str: ...
def solitaire_decode(text: str, parameters: PolySolitaireParameters) -> str: ...
def slidefair_encode(text: str, parameters: PolyKeyParameters) -> str: ...
def slidefair_decode(text: str, parameters: PolyKeyParameters) -> str: ...
def portax(text: str, parameters: PolyKeyParameters) -> str: ...
def ragbaby_encode(text: str, parameters: PolyRagbabyParameters) -> str: ...
def ragbaby_decode(text: str, parameters: PolyRagbabyParameters) -> str: ...
def condi_encode(text: str, parameters: PolyCondiParameters) -> str: ...
def condi_decode(text: str, parameters: PolyCondiParameters) -> str: ...
def nicodemus_encode(text: str, parameters: PolyNicodemusParameters) -> str: ...
def nicodemus_decode(text: str, parameters: PolyNicodemusParameters) -> str: ...
def quagmire_encode(text: str, parameters: PolyQuagmireParameters) -> str: ...
def quagmire_decode(text: str, parameters: PolyQuagmireParameters) -> str: ...
def phillips_encode(text: str, parameters: PolyPhillipsParameters) -> str: ...
def phillips_decode(text: str, parameters: PolyPhillipsParameters) -> str: ...
def chaocipher_encode(text: str, parameters: PolyChaocipherParameters) -> str: ...
def chaocipher_decode(text: str, parameters: PolyChaocipherParameters) -> str: ...
def playfair_encode(
    text: str, parameters: PolyPlayfairParameters
) -> PolyPreparedResult: ...
def playfair_decode(
    text: str, parameters: PolyPlayfairParameters
) -> PolyPreparedResult: ...
def seriated_playfair_encode(
    text: str, parameters: PolySeriatedPlayfairParameters
) -> PolyPreparedResult: ...
def seriated_playfair_decode(
    text: str, parameters: PolySeriatedPlayfairParameters
) -> PolyPreparedResult: ...
def two_square_encode(text: str, parameters: PolySquaresParameters) -> str: ...
def two_square_decode(text: str, parameters: PolySquaresParameters) -> str: ...
def four_square_encode(text: str, parameters: PolySquaresParameters) -> str: ...
def four_square_decode(text: str, parameters: PolySquaresParameters) -> str: ...
def hill_encode(text: str, parameters: PolyHillParameters) -> PolyHillResult: ...
def hill_decode(text: str, parameters: PolyHillParameters) -> PolyHillResult: ...
def digrafid_encode(
    text: str, parameters: PolyDigrafidParameters
) -> PolyDigrafidResult: ...
def digrafid_decode(
    text: str, parameters: PolyDigrafidParameters
) -> PolyDigrafidResult: ...
def tri_square_encode(text: str, parameters: PolyTriSquareParameters) -> str: ...
def tri_square_decode(text: str, parameters: PolyTriSquareParameters) -> str: ...
def scytale_encode(text: str, parameters: dict[str, Any]) -> str: ...
def scytale_decode(text: str, parameters: dict[str, Any]) -> str: ...
def rail_fence_encode(text: str, parameters: dict[str, Any]) -> str: ...
def rail_fence_decode(text: str, parameters: dict[str, Any]) -> str: ...
def redefence_encode(text: str, parameters: dict[str, Any]) -> str: ...
def redefence_decode(text: str, parameters: dict[str, Any]) -> str: ...
def sequence_transposition_encode(text: str, parameters: dict[str, Any]) -> str: ...
def sequence_transposition_decode(text: str, parameters: dict[str, Any]) -> str: ...
def skip_encode(text: str, parameters: dict[str, Any]) -> str: ...
def skip_decode(text: str, parameters: dict[str, Any]) -> str: ...
def columnar_encode(text: str, parameters: dict[str, Any]) -> str: ...
def columnar_decode(text: str, parameters: dict[str, Any]) -> str: ...
def complete_columnar_encode(
    text: str, parameters: dict[str, Any]
) -> dict[str, Any]: ...
def complete_columnar_decode(
    text: str, parameters: dict[str, Any]
) -> dict[str, Any]: ...
def double_columnar_encode(text: str, parameters: dict[str, Any]) -> str: ...
def double_columnar_decode(text: str, parameters: dict[str, Any]) -> str: ...
def myszkowski_encode(text: str, parameters: dict[str, Any]) -> str: ...
def myszkowski_decode(text: str, parameters: dict[str, Any]) -> str: ...
def amsco_encode(text: str, parameters: dict[str, Any]) -> str: ...
def amsco_decode(text: str, parameters: dict[str, Any]) -> str: ...
def route_encode(text: str, parameters: dict[str, Any]) -> str: ...
def route_decode(text: str, parameters: dict[str, Any]) -> str: ...
def spiral_encode(text: str, parameters: dict[str, Any]) -> str: ...
def spiral_decode(text: str, parameters: dict[str, Any]) -> str: ...
def caesar_box_encode(text: str, parameters: dict[str, Any]) -> str: ...
def caesar_box_decode(text: str, parameters: dict[str, Any]) -> str: ...
def turning_grille_encode(text: str, parameters: dict[str, Any]) -> str: ...
def turning_grille_decode(text: str, parameters: dict[str, Any]) -> str: ...
def bifid_encode(text: str, parameters: dict[str, Any]) -> str: ...
def bifid_decode(text: str, parameters: dict[str, Any]) -> str: ...
def trifid_encode(text: str, parameters: dict[str, Any]) -> str: ...
def trifid_decode(text: str, parameters: dict[str, Any]) -> str: ...
def adfgx_encode(text: str, parameters: dict[str, Any]) -> str: ...
def adfgx_decode(text: str, parameters: dict[str, Any]) -> str: ...
def adfgvx_encode(text: str, parameters: dict[str, Any]) -> str: ...
def adfgvx_decode(text: str, parameters: dict[str, Any]) -> str: ...
def nihilist_substitution_encode(
    text: str, parameters: dict[str, Any]
) -> list[int]: ...
def nihilist_substitution_decode(
    tokens: list[int | str], parameters: dict[str, Any]
) -> str: ...
def bazeries_encode(text: str, parameters: dict[str, Any]) -> str: ...
def bazeries_decode(text: str, parameters: dict[str, Any]) -> str: ...
def fractionated_morse_encode(
    text: str, parameters: dict[str, Any]
) -> dict[str, Any]: ...
def fractionated_morse_decode(
    text: str, parameters: dict[str, Any]
) -> dict[str, Any]: ...
def morbit_encode(text: str, parameters: dict[str, Any]) -> dict[str, Any]: ...
def morbit_decode(text: str, parameters: dict[str, Any]) -> dict[str, Any]: ...
def pollux_encode(text: str, parameters: dict[str, Any]) -> dict[str, Any]: ...
def pollux_decode(text: str, parameters: dict[str, Any]) -> dict[str, Any]: ...
def cardan_extract(text: str, parameters: dict[str, Any]) -> str: ...
def cardan_overlay(text: str, parameters: dict[str, Any]) -> dict[str, Any]: ...
def aes_encrypt_blocks(data: bytes, key: bytes) -> bytes:
    """Raw AES-128/192/256 whole blocks, <=16 MiB; no padding or authentication."""
    ...

def aes_decrypt_blocks(data: bytes, key: bytes) -> bytes:
    """Raw AES inverse; bytes do not prove key correctness or authenticity."""
    ...

def enigma(text: str, parameters: dict[str, object]) -> dict[str, object]:
    """Enigma I/M3: required explicit settings; text/final_windows/optional trace.

    Default strict A-Z; text_mode='preserve' retains case and other scalars.
    Input <=1 MiB; trace <=65536 letters. Reset windows for reciprocal decoding.
    Historical only. Settings and traces are sensitive; no automatic capture.
    """
    ...

def m94_encode(text: str, parameters: dict[str, object]) -> dict[str, object]:
    """Encipher exact A-Z with standard wheels and explicit per-block rows."""
    ...

def m94_decode(text: str, parameters: dict[str, object]) -> dict[str, object]:
    """Decipher with identical wheel order and explicit per-block rows."""
    ...

def jefferson_encode(text: str, parameters: dict[str, object]) -> dict[str, object]:
    """Encipher caller-configured numbered wheels with explicit per-block rows."""
    ...

def jefferson_decode(text: str, parameters: dict[str, object]) -> dict[str, object]:
    """Reverse the exact configured wheels and rows, without guessing."""
    ...

def m138a_encode(text: str, parameters: dict[str, object]) -> dict[str, object]:
    """Encipher30-track M-138-A with100 explicit strips and selected IDs."""
    ...

def m138a_decode(text: str, parameters: dict[str, object]) -> dict[str, object]:
    """Reverse the raw30-track strip transform with the same series and rows."""
    ...

def book_encode(
    source: str, text: str, parameters: dict[str, Any]
) -> dict[str, Any]: ...
def keyboard_coordinates_encode(
    text: str, parameters: dict[str, Any]
) -> dict[str, Any]: ...
def keyboard_coordinates_decode(
    coordinates: list[list[int | str]], parameters: dict[str, Any]
) -> dict[str, Any]: ...
def keyboard_shift_encode(text: str, parameters: dict[str, Any]) -> dict[str, Any]: ...
def keyboard_shift_decode(text: str, parameters: dict[str, Any]) -> dict[str, Any]: ...
def symbol_tokens_decode(text: str, parameters: dict[str, Any]) -> dict[str, Any]: ...
def symbol_tokens_encode(text: str, parameters: dict[str, Any]) -> dict[str, Any]: ...
def language_score(
    request: dict[str, object], *, cancellation: CancellationToken | None = None
) -> dict[str, object]: ...
def period_estimate(
    request: dict[str, object], *, cancellation: CancellationToken | None = None
) -> dict[str, object]: ...
def caesar_rank(
    request: dict[str, object], *, cancellation: CancellationToken | None = None
) -> dict[str, object]: ...
def affine_rank(
    request: dict[str, object], *, cancellation: CancellationToken | None = None
) -> dict[str, object]: ...
def vigenere_rank(
    request: dict[str, object], *, cancellation: CancellationToken | None = None
) -> dict[str, object]: ...
def transposition_rank(
    request: dict[str, object], *, cancellation: CancellationToken | None = None
) -> dict[str, object]: ...
def homophonic_inspect(
    request: dict[str, object], *, cancellation: CancellationToken | None = None
) -> dict[str, object]: ...
def crib_verify(
    request: dict[str, object], *, cancellation: CancellationToken | None = None
) -> dict[str, object]: ...
def frequency_compare(
    request: dict[str, object], *, cancellation: CancellationToken | None = None
) -> dict[str, object]:
    """Compare caller frequencies with explicit counts/proportions; no p-value."""
    ...

def stream_auth_encrypt(data: bytes, parameters_json: str) -> tuple[bytes, bytes]:
    """Return packed ciphertext and detached original Grain128a tag bytes."""
    ...

def stream_auth_decrypt(data: bytes, tag: bytes, parameters_json: str) -> bytes:
    """Verify the complete detached tag before returning packed plaintext."""
    ...

def stream_encrypt(data: bytes, parameters_json: str) -> bytes:
    """Encrypt a raw profile with exact packed bit counts and zero padding."""
    ...

def stream_decrypt(data: bytes, parameters_json: str) -> bytes:
    """Decrypt raw bytes or packed bits; output has no authentication."""
    ...

def stream_transform(
    profile: str, data: bytes, key: bytes, nonce: bytes, counter: int
) -> bytes:
    """Apply an exact raw stream profile (<=16 MiB), with required nonce/counter.

    Profiles: chacha8, chacha12, chacha20, xchacha20, salsa20_12, salsa20.
    Key is exactly 32 bytes. Nonce is 12/24/8 bytes; counter is a block index.
    Unauthenticated, malleable; caller prevents nonce/position reuse.
    Reduced rounds are experimental; Salsa backend lacks an independent audit.
    """
    ...

def vernam(data: bytes, pad: bytes) -> bytes:
    """Educational exact-pad XOR (<=16 MiB each), including empty/empty.

    Uniform independent one-use pad delivery is external; no pad management.
    """
    ...

class CodebookEntry(TypedDict):
    alternatives: list[str]
    codes: list[str]

class CodebookDefinition(TypedDict):
    entries: list[CodebookEntry]
    null_codes: NotRequired[list[str]]
    cancel_codes: NotRequired[list[str]]

class SyllabaryDefinition(TypedDict):
    cells: list[str]
    row_labels: str
    column_labels: str

class CodebookUnit(TypedDict):
    token_index: int
    alternatives: list[str]

class CodebookReport(TypedDict):
    units: list[CodebookUnit]
    null_indices: list[int]
    canceled_indices: list[int]
    cancel_indices: list[int]

def malespin(text: str) -> str: ...
def vatsyayana(
    text: str, pairs: list[tuple[str, str]] | list[list[str]], unmapped: str = "reject"
) -> str: ...
def nomenclator_encode(
    units: list[str], definition: CodebookDefinition
) -> list[str]: ...
def nomenclator_decode(
    tokens: list[str], definition: CodebookDefinition
) -> CodebookReport: ...
def syllabary_encode(
    units: list[str], definition: SyllabaryDefinition
) -> list[str]: ...
def syllabary_decode(
    tokens: list[str], definition: SyllabaryDefinition
) -> CodebookReport: ...
def great_cipher_encode(units: list[str]) -> list[str]: ...
def great_cipher_decode(tokens: list[str]) -> CodebookReport: ...
def substitution_solve(
    request: dict[str, object], *, cancellation: CancellationToken | None = None
) -> dict[str, object]:
    """Bounded exact bijection classes with caller dictionary and model."""
    ...

def family_suggest(
    request: dict[str, object], *, cancellation: CancellationToken | None = None
) -> dict[str, object]:
    """Evidence and alternatives under the explicit ASCII classical profile."""
    ...

def wheatstone_encode(text: str, parameters: dict[str, object]) -> dict[str, object]:
    """Source-qualified Wheatstone encode; text, final alignment and optional trace."""
    ...

def wheatstone_decode(text: str, parameters: dict[str, object]) -> dict[str, object]:
    """Source-qualified Wheatstone decode; text, final alignment and optional trace."""
    ...

def kryha_encode(text: str, parameters: dict[str, object]) -> dict[str, object]:
    """Source-qualified Kryha encode; text, final alignment and optional trace."""
    ...

def kryha_decode(text: str, parameters: dict[str, object]) -> dict[str, object]:
    """Source-qualified Kryha decode; text, final alignment and optional trace."""
    ...

def alberti_encode(text: str, parameters: dict[str, object]) -> dict[str, object]:
    """Source-qualified Alberti encode; text, final alignment and optional trace."""
    ...

def alberti_decode(text: str, parameters: dict[str, object]) -> dict[str, object]:
    """Source-qualified Alberti decode; text, final alignment and optional trace."""
    ...

def lorenz_encode(codes: list[int], parameters: dict[str, object]) -> dict[str, object]:
    """Encipher exact five-bit codes with explicit Lorenz profile and histories."""
    ...

def lorenz_decode(codes: list[int], parameters: dict[str, object]) -> dict[str, object]:
    """Decode five-bit codes; KT feedback uses recovered plaintext history."""
    ...

def hagelin_encode(text: str, parameters: dict[str, object]) -> dict[str, object]:
    """Encipher a precise Hagelin pin/lug profile using the Core implementation."""
    ...

def hagelin_decode(text: str, parameters: dict[str, object]) -> dict[str, object]:
    """Decipher with the same required profile, pins, lugs and logical contacts."""
    ...

def t52ab_encode(codes: list[int], parameters: dict[str, object]) -> dict[str, object]:
    """Encipher unpacked codes through the Core T52a/b XOR/switch network."""
    ...

def t52ab_decode(codes: list[int], parameters: dict[str, object]) -> dict[str, object]:
    """Inverse-permute then XOR with the original explicit cam/plug settings."""
    ...

def nema_encode(text: str, parameters: dict[str, object]) -> dict[str, object]:
    """Encipher with Model45 operational/training wheels and lower-row windows."""
    ...

def nema_decode(text: str, parameters: dict[str, object]) -> dict[str, object]:
    """Reciprocal NEMA deciphering with original explicit wheel/window settings."""
    ...

def typex_encode(text: str, parameters: dict[str, object]) -> dict[str, object]:
    """Encipher prepared A-Z contacts using complete configured Typex Mk22 settings."""
    ...

def typex_decode(text: str, parameters: dict[str, object]) -> dict[str, object]:
    """Decipher from the same original configured Typex Mk22 windows."""
    ...

def sigaba_encode(text: str, parameters: dict[str, object]) -> dict[str, object]:
    """Run prepared A-Z contacts through the Core-owned SIGABA encode mechanism."""
    ...

def sigaba_decode(text: str, parameters: dict[str, object]) -> dict[str, object]:
    """Run prepared A-Z contacts through the Core-owned SIGABA decode mechanism."""
    ...

def kl7_encode(text: str, parameters: dict[str, object]) -> dict[str, object]:
    """Run prepared A-Z contacts through the Core-owned KL7 encode mechanism."""
    ...

def kl7_decode(text: str, parameters: dict[str, object]) -> dict[str, object]:
    """Run prepared A-Z contacts through the Core-owned KL7 decode mechanism."""
    ...

def fialka_encode(codes: list[int], parameters: dict[str, object]) -> dict[str, object]:
    """Execute the Core-owned FIALKA encode mechanism with explicit state."""
    ...

def fialka_decode(codes: list[int], parameters: dict[str, object]) -> dict[str, object]:
    """Execute the Core-owned FIALKA decode mechanism with explicit state."""
    ...

def red_encode(text: str, parameters: dict[str, object]) -> dict[str, object]:
    """Execute the Core-owned RED encode mechanism with explicit state."""
    ...

def red_decode(text: str, parameters: dict[str, object]) -> dict[str, object]:
    """Execute the Core-owned RED decode mechanism with explicit state."""
    ...

def purple_encode(text: str, parameters: dict[str, object]) -> dict[str, object]:
    """Execute the Core-owned PURPLE encode mechanism with explicit state."""
    ...

def purple_decode(text: str, parameters: dict[str, object]) -> dict[str, object]:
    """Execute the Core-owned PURPLE decode mechanism with explicit state."""
    ...

def xxtea_encrypt_words(data: bytes, key: bytes) -> bytes:
    """Encrypt one complete little-endian word sequence; no padding or suffix."""
    ...

def xxtea_decrypt_words(data: bytes, key: bytes) -> bytes:
    """Decrypt one complete word sequence; success does not verify integrity."""
    ...

def aes_mode_encrypt(data: bytes, parameters_json: str) -> bytes:
    """Encrypt an explicit AES byte mode; no authentication or implicit IV/padding."""
    ...

def aes_mode_decrypt(data: bytes, parameters_json: str) -> bytes:
    """Return bytes only after complete padding validation; padding is not integrity."""
    ...

def aead_encrypt(
    data: bytes, associated_data: bytes, parameters_json: str
) -> tuple[bytes, bytes]:
    """Return ciphertext and a full detached tag for an explicit profile."""
    ...

def aead_decrypt(
    data: bytes, associated_data: bytes, tag: bytes, parameters_json: str
) -> bytes:
    """Verify the complete ciphertext/AAD/tag before returning any plaintext."""
    ...

def aes_siv_encrypt(
    data: bytes, associated_data: list[bytes], parameters_json: str
) -> tuple[bytes, bytes]:
    """Encrypt with nonce-free SIV and ordered AAD components."""
    ...

def aes_siv_decrypt(
    data: bytes, associated_data: list[bytes], tag: bytes, parameters_json: str
) -> bytes:
    """Authenticate SIV and ordered AAD components before returning plaintext."""
    ...

def aes_key_wrap(data: bytes, parameters_json: str) -> bytes:
    """Wrap exact key bytes with the explicit RFC3394 or RFC5649 profile."""
    ...

def aes_key_unwrap(data: bytes, parameters_json: str) -> bytes:
    """Verify the complete wrapping before returning any key data."""
    ...

def fpe_encrypt(digits: list[int], parameters_json: str) -> list[int]: ...
def fpe_decrypt(digits: list[int], parameters_json: str) -> list[int]: ...
def openssl_decrypt(data: bytes, parameters_json: str) -> bytes: ...
def age_decrypt(data: bytes, parameters_json: str) -> bytes: ...
def ecdh_agree(data: bytes, parameters_json: str) -> bytes:
    """Compute a raw32-byte ECDH secret; apply an explicit context-bound KDF."""
    ...

def rsa_oaep_encrypt(data: bytes, key: bytes, parameters_json: str) -> bytes:
    """Encrypt bytes with explicit RSA-OAEP SHA256 and fresh system randomness."""
    ...

def rsa_oaep_decrypt(data: bytes, key: bytes, parameters_json: str) -> bytes:
    """Decrypt RSA-OAEP with matching label and blinded private arithmetic."""
    ...

def rsa_pkcs1_v1_5_decrypt(data: bytes, key: bytes, parameters_json: str) -> bytes:
    """Return unauthenticated legacy bytes, including implicit-rejection bytes."""
    ...

def dh_agree(data: bytes, key: bytes, parameters_json: str) -> bytes:
    """Compute a raw RFC7919 secret with exact named-group encodings and no KDF."""

def sm2_encrypt(data: bytes, key: bytes, parameters_json: str) -> bytes:
    """Encrypt nonempty bytes with an explicit SM2/SM3 ciphertext representation."""

def sm2_decrypt(data: bytes, key: bytes, parameters_json: str) -> bytes:
    """Validate SM2/SM3 ciphertext before returning any recovered bytes."""

def ies_encrypt(data: bytes, key: bytes, parameters_json: str) -> bytes:
    """Encrypt with an exact ephemeral ECIES/DHIES KDF2/HMAC-SHA256 suite."""

def ies_decrypt(data: bytes, key: bytes, parameters_json: str) -> bytes:
    """Authenticate the full IES ciphertext and context before returning bytes."""

def elgamal_encrypt(data: bytes, key: bytes, parameters_json: str) -> bytes:
    """Apply the exact raw prime-order group profile without text or padding guesses."""

def elgamal_decrypt(data: bytes, key: bytes, parameters_json: str) -> bytes:
    """Apply the exact raw prime-order group profile without text or padding guesses."""

def cramer_shoup_encrypt(data: bytes, key: bytes, parameters_json: str) -> bytes:
    """Apply the exact raw prime-order group profile without text or padding guesses."""

def cramer_shoup_decrypt(data: bytes, key: bytes, parameters_json: str) -> bytes:
    """Apply the exact raw prime-order group profile without text or padding guesses."""

def rabin_encrypt(data: list[str], key: bytes, parameters_json: str) -> list[str]:
    """Apply a bounded educational reference profile to exact tokens."""

def rabin_decrypt(data: list[str], key: bytes, parameters_json: str) -> list[list[str]]:
    """Apply a bounded educational reference profile to exact tokens."""

def goldwasser_micali_encrypt(
    data: list[str], key: bytes, parameters_json: str
) -> list[str]:
    """Apply a bounded educational reference profile to exact tokens."""

def goldwasser_micali_decrypt(
    data: list[str], key: bytes, parameters_json: str
) -> list[str]:
    """Apply a bounded educational reference profile to exact tokens."""

def benaloh_encrypt(data: list[str], key: bytes, parameters_json: str) -> list[str]:
    """Apply a bounded educational reference profile to exact tokens."""

def benaloh_decrypt(data: list[str], key: bytes, parameters_json: str) -> list[str]:
    """Apply a bounded educational reference profile to exact tokens."""

def merkle_hellman_encrypt(
    data: list[str], key: bytes, parameters_json: str
) -> list[str]:
    """Apply a bounded educational reference profile to exact tokens."""

def merkle_hellman_decrypt(
    data: list[str], key: bytes, parameters_json: str
) -> list[str]:
    """Apply a bounded educational reference profile to exact tokens."""

def ml_kem_keygen(parameters_json: str) -> tuple[bytes, bytes]:
    """Return a fresh FIPS 203 (public_key, expanded_private_key) pair."""

def ml_kem_encapsulate(public_key: bytes, parameters_json: str) -> tuple[bytes, bytes]:
    """Return a fresh FIPS 203 (ciphertext, shared_secret) pair."""

def ml_kem_decapsulate(
    ciphertext: bytes, private_key: bytes, parameters_json: str
) -> bytes:
    """Return a 32-byte FIPS 203 shared secret with implicit rejection."""

def kyber_decapsulate(
    ciphertext: bytes, private_key: bytes, parameters_json: str
) -> bytes:
    """Return the 32-byte shared secret from a Kyber 3.0 SHAKE exchange."""

def frodo_kem_decapsulate(
    ciphertext: bytes, private_key: bytes, parameters_json: str
) -> bytes:
    """Decapsulate one raw ciphertext with the explicit frodo kem profile."""

def hqc_decapsulate(
    ciphertext: bytes, private_key: bytes, parameters_json: str
) -> bytes:
    """Decapsulate one raw ciphertext with the explicit hqc profile."""

def bike_decapsulate(
    ciphertext: bytes, private_key: bytes, parameters_json: str
) -> bytes:
    """Decapsulate a raw BIKE-L1 Round 4 ciphertext in its explicit profile."""

def ntru_kem_decapsulate(
    ciphertext: bytes, private_key: bytes, parameters_json: str
) -> bytes:
    """Decapsulate a raw NTRU-HPS-2048-509 ciphertext in its explicit profile."""

def paillier_add(
    left: bytes, right: bytes, public_modulus: bytes, parameters_json: str
) -> bytes:
    """Add two canonical ciphertexts using the explicit public modulus and profile."""

def damgard_jurik_add(
    left: bytes, right: bytes, public_modulus: bytes, parameters_json: str
) -> bytes:
    """Add two canonical ciphertexts using the explicit public modulus and profile."""

def ntru_encrypt_encrypt(
    input: bytes, public_key: bytes, parameters_json: str
) -> bytes:
    """Encrypt one bounded educational lattice example."""

def ntru_encrypt_decrypt(
    input: bytes, private_key: bytes, parameters_json: str
) -> bytes:
    """Decrypt one bounded educational lattice example."""

def regev_encrypt(input: bytes, public_key: bytes, parameters_json: str) -> bytes:
    """Encrypt one bounded educational lattice example."""

def regev_decrypt(input: bytes, private_key: bytes, parameters_json: str) -> bytes:
    """Decrypt one bounded educational lattice example."""

def classic_mceliece_decapsulate(
    ciphertext: bytes, private_key: bytes, parameters_json: str
) -> bytes:
    """Decapsulate one raw ciphertext with the explicit classic mceliece profile."""

def bfv_add(left: bytes, right: bytes, parameters_json: str) -> bytes:
    """Evaluate a public homomorphic operation in the fixed named profile."""

def bgv_add(left: bytes, right: bytes, parameters_json: str) -> bytes:
    """Evaluate a public homomorphic operation in the fixed named profile."""

def ckks_add(left: bytes, right: bytes, parameters_json: str) -> bytes:
    """Evaluate a public homomorphic operation in the fixed named profile."""

def tfhe_not(ciphertext: bytes, parameters_json: str) -> bytes:
    """Evaluate a public homomorphic operation in the fixed named profile."""

# Exact named-port sequence analyses. Requests use the canonical JSON shapes.
def sequence_hamming(request: dict[str, Any] | str) -> dict[str, Any]: ...
def sequence_edit_distance(request: dict[str, Any] | str) -> dict[str, Any]: ...
def sequence_jaro(request: dict[str, Any] | str) -> dict[str, Any]: ...
def sequence_lcs(request: dict[str, Any] | str) -> dict[str, Any]: ...
def sequence_common_spans(request: dict[str, Any] | str) -> dict[str, Any]: ...
def sequence_ratcliff_obershelp(request: dict[str, Any] | str) -> dict[str, Any]: ...
def sequence_monge_elkan(request: dict[str, Any] | str) -> dict[str, Any]: ...
def sequence_align(request: dict[str, Any] | str) -> dict[str, Any]: ...
def sequence_dtw(request: dict[str, Any] | str) -> dict[str, Any]: ...
def sequence_set_similarity(request: dict[str, Any] | str) -> dict[str, Any]: ...
def sequence_vector_similarity(request: dict[str, Any] | str) -> dict[str, Any]: ...
def sequence_tfidf_model(request: dict[str, Any] | str) -> dict[str, Any]: ...
def sequence_tfidf_compare(request: dict[str, Any] | str) -> dict[str, Any]: ...
def sequence_exact_search(request: dict[str, Any] | str) -> dict[str, Any]: ...
def sequence_multi_search(request: dict[str, Any] | str) -> dict[str, Any]: ...
def sequence_bitap(request: dict[str, Any] | str) -> dict[str, Any]: ...
def sequence_diff(request: dict[str, Any] | str) -> dict[str, Any]: ...
def text_beider_morse(request: dict[str, Any] | str) -> dict[str, Any]: ...
def text_daitch_mokotoff(request: dict[str, Any] | str) -> dict[str, Any]: ...
def text_graphemes(request: dict[str, Any] | str) -> dict[str, Any]: ...
def text_match_rating(request: dict[str, Any] | str) -> dict[str, Any]: ...
def text_phonetic(request: dict[str, Any] | str) -> dict[str, Any]: ...
def text_regex(request: dict[str, Any] | str) -> dict[str, Any]: ...
def text_scalar_weave(request: dict[str, Any] | str) -> dict[str, Any]: ...
def text_select_words(request: dict[str, Any] | str) -> dict[str, Any]: ...
def text_sort(request: dict[str, Any] | str) -> dict[str, Any]: ...
def text_tokenize(request: dict[str, Any] | str) -> dict[str, Any]: ...
def text_unicode_transform(request: dict[str, Any] | str) -> dict[str, Any]: ...

# Bounded numeric analysis, with exact Python integers in reports.
def number_roman(request: dict[str, Any] | str) -> dict[str, Any]: ...
def number_balanced_ternary(request: dict[str, Any] | str) -> dict[str, Any]: ...
def number_gray(request: dict[str, Any] | str) -> dict[str, Any]: ...
def number_decimal_check(request: dict[str, Any] | str) -> dict[str, Any]: ...
def number_crt(request: dict[str, Any] | str) -> dict[str, Any]: ...
def number_primality(request: dict[str, Any] | str) -> dict[str, Any]: ...
def number_sieve(request: dict[str, Any] | str) -> dict[str, Any]: ...
def number_factor(request: dict[str, Any] | str) -> dict[str, Any]: ...
def number_recurrence(request: dict[str, Any] | str) -> dict[str, Any]: ...
def number_lehmer(request: dict[str, Any] | str) -> dict[str, Any]: ...
def number_factoradic(request: dict[str, Any] | str) -> dict[str, Any]: ...
def number_lexicographic_rank(request: dict[str, Any] | str) -> dict[str, Any]: ...
def number_partitions(request: dict[str, Any] | str) -> dict[str, Any]: ...
def number_de_bruijn(request: dict[str, Any] | str) -> dict[str, Any]: ...
def number_permutation_list(request: dict[str, Any] | str) -> dict[str, Any]: ...
def number_matrix(request: dict[str, Any] | str) -> dict[str, Any]: ...
def number_interpolation(request: dict[str, Any] | str) -> dict[str, Any]: ...
def number_entropy(request: dict[str, Any] | str) -> dict[str, Any]: ...
def number_correlation(request: dict[str, Any] | str) -> dict[str, Any]: ...
def number_runs(request: dict[str, Any] | str) -> dict[str, Any]: ...
def number_benford(request: dict[str, Any] | str) -> dict[str, Any]: ...
def number_markov(request: dict[str, Any] | str) -> dict[str, Any]: ...
def number_letter_values(request: dict[str, Any] | str) -> dict[str, Any]: ...

# Explicit bounded graph and formal operations.
def graph_traversal(request: dict[str, Any] | str) -> dict[str, Any]: ...
def graph_weighted_path(request: dict[str, Any] | str) -> dict[str, Any]: ...
def graph_all_pairs_paths(request: dict[str, Any] | str) -> dict[str, Any]: ...
def graph_disjoint_sets(request: dict[str, Any] | str) -> dict[str, Any]: ...
def graph_bipartite_matching(request: dict[str, Any] | str) -> dict[str, Any]: ...
def logic_exact_cover(
    request: dict[str, Any] | str, *, cancel: CancellationToken | None = None
) -> dict[str, Any]: ...
def logic_dpll(
    request: dict[str, Any] | str, *, cancel: CancellationToken | None = None
) -> dict[str, Any]: ...
def logic_cdcl(
    request: dict[str, Any] | str, *, cancel: CancellationToken | None = None
) -> dict[str, Any]: ...
def esolang_lambda(
    request: dict[str, Any] | str, *, cancel: CancellationToken | None = None
) -> dict[str, Any]: ...
def esolang_ski(
    request: dict[str, Any] | str, *, cancel: CancellationToken | None = None
) -> dict[str, Any]: ...
def esolang_cellular_automaton(request: dict[str, Any] | str) -> dict[str, Any]: ...
def number_lfsr(request: dict[str, Any] | str) -> dict[str, Any]: ...
def number_prng(request: dict[str, Any] | str) -> dict[str, Any]: ...

# Native binary representations. Python ints and bytes preserve all 64-bit values.
class BitPackOptions(TypedDict):
    bit_order: Literal["msb", "lsb"]
    tail: NotRequired[Literal["reject", "pad_zero"]]

class BitUnpackOptions(TypedDict):
    bit_order: Literal["msb", "lsb"]
    valid_bits: int

class BitMaskOptions(TypedDict):
    unit_bytes: NotRequired[Literal[1, 2, 4, 8]]
    mask: int

class BitCountOptions(TypedDict):
    unit_bytes: NotRequired[Literal[1, 2, 4, 8]]
    kind: Literal["population", "leading_zeros", "trailing_zeros"]

class FixedIntegerOptions(TypedDict):
    bits: Literal[8, 16, 32, 64]
    byte_order: Literal["big", "little"]
    signedness: Literal["signed", "unsigned"]

class IntegerBatch(TypedDict):
    signedness: Literal["signed", "unsigned"]
    values: list[int]

class BcdOptions(TypedDict):
    profile: Literal["unsigned_packed", "unsigned_unpacked", "signed_packed"]
    digits: int

class BcdDecodeOptions(BcdOptions):
    allow_unsigned_sign: NotRequired[bool]

class BcdResult(TypedDict):
    digits: str
    negative: bool

class VarintOptions(TypedDict):
    profile: Literal["uleb128", "sleb128", "protobuf_uint64", "zigzag64"]

class VarintDecodeOptions(VarintOptions):
    mode: Literal["prefix", "full", "batch"]
    allow_noncanonical: NotRequired[bool]

class VarintRecord(TypedDict):
    value: int
    consumed: int

class Ieee754Options(TypedDict):
    format: Literal["binary32", "binary64"]
    byte_order: Literal["big", "little"]

class Ieee754Record(TypedDict):
    bits: int
    sign: bool
    biased_exponent: int
    fraction: int
    classification: Literal[
        "zero", "subnormal", "normal", "infinity", "quiet_nan", "signaling_nan"
    ]

class QrReedSolomonField(TypedDict):
    profile: Literal["qr-rs-gf256"]

class CustomReedSolomonField(TypedDict):
    profile: Literal["custom"]
    polynomial: int
    generator: int
    first_root: int

class ReedSolomonOptions(TypedDict):
    field: QrReedSolomonField | CustomReedSolomonField
    parity_bytes: int
    work_limit: NotRequired[int | None]

class ReedSolomonEncoded(TypedDict):
    parity: bytes
    codeword: bytes

class ReedSolomonCorrected(TypedDict):
    message: bytes
    codeword: bytes
    positions: list[int]
    initial_syndromes: list[int]
    verified_syndromes: list[int]

class NoncryptoHashOptions(TypedDict):
    profile: Literal["xxh32", "xxh64", "murmur3_x86_32", "murmur3_x64_128"]
    seed: NotRequired[int]

class Base64UrlOptions(TypedDict):
    padding: NotRequired[Literal["required", "forbidden"]]

def pack_bits(data: bytes, options: BitPackOptions) -> tuple[bytes, int]: ...
def unpack_bits(data: bytes, options: BitUnpackOptions) -> tuple[bytes, int]: ...
def mask_bytes(data: bytes, options: BitMaskOptions) -> bytes: ...
def count_bits(data: bytes, options: BitCountOptions) -> list[int]: ...
def fixed_integer_encode(values: list[int], options: FixedIntegerOptions) -> bytes: ...
def fixed_integer_decode(data: bytes, options: FixedIntegerOptions) -> IntegerBatch: ...
def bcd_encode(digits: str, negative: bool, options: BcdOptions) -> bytes: ...
def bcd_decode(data: bytes, options: BcdDecodeOptions) -> BcdResult: ...
def varint_encode(values: list[int], options: VarintOptions) -> bytes: ...
def varint_decode(data: bytes, options: VarintDecodeOptions) -> list[VarintRecord]: ...
def ieee754_inspect(data: bytes, options: Ieee754Options) -> list[Ieee754Record]: ...
def reed_solomon_encode(
    blocks: list[bytes], options: ReedSolomonOptions
) -> list[ReedSolomonEncoded]: ...
def reed_solomon_decode(
    blocks: list[tuple[bytes, list[int]]], options: ReedSolomonOptions
) -> list[ReedSolomonCorrected]: ...
def noncrypto_hash(data: bytes, options: NoncryptoHashOptions) -> str: ...
def siphash24(data: bytes, key: bytes) -> str: ...
def base32hex_encode(data: bytes) -> str: ...
def base32hex_decode(text: str) -> bytes: ...
def base64url_encode(data: bytes, options: Base64UrlOptions | None = None) -> str: ...
def base64url_decode(text: str, options: Base64UrlOptions | None = None) -> bytes: ...

class Lz77Literal(TypedDict):
    kind: Literal["literal"]
    byte: int

class Lz77Match(TypedDict):
    kind: Literal["match"]
    distance: int
    length: int

class Lz78Token(TypedDict):
    index: int
    byte: int | None

class CodingFrequency(TypedDict):
    symbol: int
    count: str

class HuffmanLength(TypedDict):
    symbol: int
    length: int

class HuffmanCode(HuffmanLength):
    code: int

class Lz4Limits(TypedDict, total=False):
    max_input: int
    max_output: int
    max_scratch: int
    max_blocks: int

class Lz4EncodeOptions(TypedDict):
    mode: Literal["block", "frame"]
    limits: NotRequired[Lz4Limits]

class Lz4BlockDecodeOptions(TypedDict):
    mode: Literal["block"]
    expected_length: int
    limits: NotRequired[Lz4Limits]

class Lz4FrameDecodeOptions(TypedDict):
    mode: Literal["frame"]
    limits: NotRequired[Lz4Limits]

class LzwGifOptions(TypedDict):
    profile: Literal["gif"]
    min_code_size: int

class LzwTiffOptions(TypedDict):
    profile: Literal["tiff"]

class EntropyEncodeOptions(TypedDict):
    profile: Literal["arithmetic16", "range32"]

class EntropyDecodeOptions(EntropyEncodeOptions):
    symbol_count: int

def packbits_encode(data: bytes) -> bytes: ...
def packbits_decode(data: bytes, *, expected_length: int | None = None) -> bytes: ...
def lz77_encode(
    data: bytes, *, window: int = 4096
) -> list[Lz77Literal | Lz77Match]: ...
def lz77_decode(
    tokens: list[Lz77Literal | Lz77Match], *, window: int = 4096
) -> bytes: ...
def lz78_encode(data: bytes) -> list[Lz78Token]: ...
def lz78_decode(tokens: list[Lz78Token]) -> bytes: ...
def bwt_encode(data: bytes) -> tuple[bytes, int]: ...
def bwt_decode(data: bytes, primary_index: int) -> bytes: ...
def mtf_encode(data: bytes, *, alphabet: bytes | None = None) -> bytes: ...
def mtf_decode(data: bytes, *, alphabet: bytes | None = None) -> bytes: ...
def lz4_encode(data: bytes, options: Lz4EncodeOptions) -> bytes: ...
def lz4_decode(
    data: bytes, options: Lz4BlockDecodeOptions | Lz4FrameDecodeOptions
) -> bytes: ...
def bzip2_encode(data: bytes, *, level: int = 1) -> bytes: ...
def bzip2_decode(data: bytes, *, concatenate: bool = False) -> bytes: ...
def lzw_encode(data: bytes, options: LzwGifOptions | LzwTiffOptions) -> bytes: ...
def lzw_decode(data: bytes, options: LzwGifOptions | LzwTiffOptions) -> bytes: ...
def huffman_construct(table: list[CodingFrequency]) -> list[HuffmanCode]: ...
def huffman_encode(
    data: bytes, table: list[CodingFrequency]
) -> tuple[bytes, int, list[HuffmanCode]]: ...
def huffman_decode(
    data: bytes, lengths: list[HuffmanLength], bit_count: int, symbol_count: int
) -> bytes: ...
def entropy_encode(
    data: bytes, table: list[CodingFrequency], options: EntropyEncodeOptions
) -> bytes: ...
def entropy_decode(
    data: bytes, table: list[CodingFrequency], options: EntropyDecodeOptions
) -> bytes: ...
def inspect_bmp(data: bytes) -> dict[str, Any]: ...
def inspect_webp(data: bytes) -> dict[str, Any]: ...
def inspect_tiff(data: bytes) -> dict[str, Any]: ...
def inspect_executable(data: bytes) -> dict[str, Any]: ...
def inspect_mpeg_audio(data: bytes) -> dict[str, Any]: ...
def inspect_ogg(data: bytes) -> dict[str, Any]: ...

ProtocolProfileId = Literal[
    "binary.cobs.decode",
    "binary.cobs.encode",
    "binary.ppp.decode",
    "binary.ppp.encode",
    "binary.slip.decode",
    "binary.slip.encode",
    "binary.sms.decode",
    "binary.sms.encode",
    "encoding.gsm7.decode",
    "encoding.gsm7.encode",
    "encoding.gsm7.pack",
    "encoding.gsm7.unpack",
    "encoding.mime_base64.decode",
    "encoding.mime_base64.encode",
    "encoding.punycode.decode",
    "encoding.punycode.encode",
    "encoding.quoted_printable.decode",
    "encoding.quoted_printable.encode",
    "text.timestamp.from_unix",
    "text.timestamp.parse",
    "text.timestamp.to_unix",
    "text.ulid.format",
    "text.ulid.parse",
    "text.uuid.format",
    "text.uuid.parse",
    "web.http_fields.parse",
    "web.uri.parse",
]

def execute_protocol_profile(
    operation: ProtocolProfileId,
    inputs: dict[str, Any],
    parameters: dict[str, Any],
) -> dict[str, Any]:
    """Run an offline Core protocol profile with native bytes for byte ports."""
    ...

GameProfileId = Literal[
    "game.cards.shuffle",
    "game.chess.apply",
    "game.chess.fen.format",
    "game.chess.fen.parse",
    "game.chess.moves",
    "game.chess.pgn.format",
    "game.chess.pgn.parse",
    "game.latin.validate",
    "game.nonogram.line",
    "game.sudoku.validate",
]

def execute_game_profile(
    operation: GameProfileId,
    inputs: dict[str, Any],
    parameters: dict[str, Any],
) -> dict[str, Any]:
    """Run a bounded offline game profile with named inputs and results."""
    ...

def execute_conversion(
    operation: Literal[
        "encoding.representation.bytes_to_bytes",
        "encoding.representation.bytes_to_text",
        "encoding.representation.text_to_bytes",
        "encoding.representation.text_to_text",
        "text.charset.transcode",
    ],
    inputs: dict[str, object],
    parameters: dict[str, object],
) -> dict[str, object]:
    """Convert using the installed Core and return typed output and evidence."""
    ...
