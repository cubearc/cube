import { createCube, type RecipeDefinition } from '../../dist/node.mjs';

const cube = await createCube();
const m94Settings={profile:'m94_v1' as const,order:[1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25] as const,row_offsets:[1]};
const m94Text:string=cube.execute({operation:'cipher.m94.encode',version:1,inputs:{text:'A',settings:m94Settings}}).text;
const wheelText:string=cube.execute({operation:'cipher.jefferson.decode',version:1,inputs:{text:'B',settings:{profile:'jefferson_configured_v1',wheels:['ABCDEFGHIJKLMNOPQRSTUVWXYZ'],order:[1],row_offsets:[1]}}}).text;
void m94Text;void wheelText;
// @ts-expect-error Historical rows must be explicitly selected for decoding.
cube.execute({operation:'cipher.m94.decode',version:1,inputs:{text:'B',settings:{profile:'m94_v1',order:m94Settings.order}}});
const primeTokens: readonly string[]=cube.execute({operation:'cipher.prime_number.encode',version:1,inputs:{text:'AB'},parameters:{profile:'indexed_primes_v1',index:{alphabet:'AB',first_index:1,max_prime:3}}}).tokens;
const multiset=cube.execute({operation:'cipher.prime_multiplication.decode',version:1,inputs:{products:['6']},parameters:{profile:'prime_multiset_v1',index:{alphabet:'AB',first_index:1,max_prime:3},max_factor_checks:10}}).groups[0];
const exactProduct: string=multiset.product;
const multiplicity: number=multiset.counts[0].count;
const residues: readonly string[]=cube.execute({operation:'cipher.modulo.encode',version:1,inputs:{text:'A'},parameters:{profile:'affine_residue_v1',alphabet:'AB',modulus:2,multiplier:'1',offset:'0',token_origin:1}}).tokens;
const trits: readonly string[]=cube.execute({operation:'cipher.triliteral.encode',version:1,inputs:{text:'AB'},parameters:{profile:'ordered_ternary_v1',alphabet:'AB',trits:'012'}}).tokens;
void primeTokens; void exactProduct; void multiplicity; void residues; void trits;
const solresol:readonly string[]=cube.execute({operation:'symbol.solresol.encode',version:1,inputs:{terms:['non','oui']},parameters:{profile:'gajewski_1902_monosyllables_v1'}}).tokens;
const glosses:readonly string[]=cube.execute({operation:'symbol.solresol.decode',version:1,inputs:{tokens:['do']},parameters:{profile:'gajewski_1902_monosyllables_v1'}}).readings[0].alternatives;
void solresol;void glosses;
// @ts-expect-error A source-qualified finite lexicon must be selected explicitly.
cube.execute({operation:'symbol.solresol.encode',version:1,inputs:{terms:[]},parameters:{}});
const phrase: string=cube.execute({operation:'cipher.key_phrase.encode',version:1,inputs:{text:'BHQ'},parameters:{phrase:'GIVEMELIBERTYORGIVEMEDEATH'}}).text;
const phraseReadings=cube.execute({operation:'cipher.key_phrase.decode',version:1,inputs:{text:'I'},parameters:{phrase:'GIVEMELIBERTYORGIVEMEDEATH'}});
const possibleText:string|null=phraseReadings.text;
const wordReport=cube.execute({operation:'cipher.arnold.encode',version:1,inputs:{pages:['A'],words:['A']},parameters:{profile:'arnold_paged_words_v1',source_id:'synthetic',index_base:1,choice:'first'}});
const exactWords:readonly string[]=wordReport.words;
void phrase;void possibleText;void exactWords;
// @ts-expect-error A phrase inverse can remain ambiguous.
const guessedPlaintext:string=phraseReadings.text;
void guessedPlaintext;
// @ts-expect-error Paginated whole-word codes require explicit pages.
cube.execute({operation:'cipher.arnold.encode',version:1,inputs:{words:['A']},parameters:{profile:'arnold_paged_words_v1',source_id:'synthetic',index_base:1,choice:'first'}});
const numbered = cube.execute({operation:'cipher.numbered_key.encode',version:1,inputs:{text:'AAA'},parameters:{alphabet:'AB',key:'ABA',preparation:'exact',rotation:0,origin:'0',width:1,choice:'round_robin'}});
const numberedTokens:readonly string[]=numbered.tokens;
const headlineRows:readonly string[]=cube.execute({operation:'cipher.headlines.encode',version:1,inputs:{headlines:['','','','','']},parameters:{profile:'aca_base',hat:'APOTHECARY',key:'CHEMIST',setting:'DRUGS',punctuation:'preserve'}}).headlines;
void numberedTokens; void headlineRows;
// @ts-expect-error Numbered Key origin is exact decimal text, never a float.
cube.execute({operation:'cipher.numbered_key.encode',version:1,inputs:{text:'A'},parameters:{alphabet:'AB',key:'ABA',preparation:'exact',rotation:0,origin:0,width:1,choice:'first'}});
// @ts-expect-error Headlines requires the explicit qualified profile.
cube.execute({operation:'cipher.headlines.encode',version:1,inputs:{headlines:[]},parameters:{hat:'A',key:'B',setting:'CDEFG',punctuation:'preserve'}});
const table: string = cube.execute({operation:'cipher.cadenus.encode',version:1,inputs:{text:'A'},parameters:{keyword:'EASY',padding:'X'}}).text;
const cm: string = cube.execute({operation:'cipher.cm_bifid.encode',version:1,inputs:{text:'A'},parameters:{input_square:'ABCDEFGHIKLMNOPQRSTUVWXYZ',output_square:'ABCDEFGHIKLMNOPQRSTUVWXYZ',period:1}}).text;
const vic: string = cube.execute({operation:'cipher.vic.encode',version:1,inputs:{text:'A'},parameters:{phrase:'ALLTHEPEOPLEAREDEADB',mnemonic:'ASINTOER',date_digits:'391752',personal_number:15,message_indicator:'60115',split_at:0,padding:''}}).text;
void table; void cm; void vic;
// @ts-expect-error Both independent squares are required.
cube.execute({operation:'cipher.cm_bifid.encode',version:1,inputs:{text:'A'},parameters:{input_square:'ABCDEFGHIKLMNOPQRSTUVWXYZ',period:1}});
// @ts-expect-error Key convention and readout are explicit, not optional guesses.
cube.execute({operation:'cipher.nihilist_transposition.encode',version:1,inputs:{text:'A'},parameters:{key:[1]}});
// @ts-expect-error VIC never supplies a missing personal number or indicator.
cube.execute({operation:'cipher.vic.encode',version:1,inputs:{text:'A'},parameters:{phrase:'ALLTHEPEOPLEAREDEADB'}});
const bellaso: string = cube.execute({ operation: 'cipher.bellaso', version: 1, inputs: { text: 'A' }, parameters: { key: 'A', unmapped: 'reject' } }).text;
void bellaso;
// @ts-expect-error A canonical countersign is required.
cube.execute({ operation: 'cipher.bellaso', version: 1, inputs: { text: 'A' }, parameters: {} });
// @ts-expect-error Folding is not a Bellaso preservation policy.
cube.execute({ operation: 'cipher.bellaso', version: 1, inputs: { text: 'A' }, parameters: { key: 'A', unmapped: 'fold' } });
const bytes: Uint8Array = cube.execute({ operation: 'encoding.base64.decode', version: 1, inputs: { input: 'AP8=' } }).output;
const text: string = cube.execute({ operation: 'encoding.base64.encode', version: 1, inputs: { input: bytes } }).output;
const joined: string = cube.execute({ operation: 'text.concat', version: 1, inputs: { left: 'Cube', right: 'Arc' }, parameters: { separator: '' } }).output;
const sum: number = cube.execute({ operation: 'number.add', version: 1, inputs: { left: 1, right: 2 } }).output;
void joined;
void sum;
cube.runRecipe({
  format_version: 1, engine_api: 1,
  input: { source: 'inline', value: { type: 'bytes', data: bytes } },
  output: { type: 'text' },
  steps: [{ operation: 'encoding.hex.encode', version: 1 }],
} satisfies RecipeDefinition);
void text;
// @ts-expect-error Text cannot be substituted for exact binary input.
cube.execute({ operation: 'encoding.base64.encode', version: 1, inputs: { input: 'text' } });
// @ts-expect-error Unknown ports are not silently dropped.
cube.execute({ operation: 'encoding.base64.decode', version: 1, inputs: { input: '', extra: '' } });
const image = cube.execute({ operation: 'image.decode', version: 1, inputs: { input: bytes } });
const qr = cube.execute({
  operation: 'image.qr.encode', version: 1, inputs: { data: bytes },
  parameters: { ecc: 'L', mask: 0, raster: { scale: 4 } },
});
const modules: Uint8Array = qr.modules;
void modules;
void image;
const artifact = cube.execute({ operation: 'file.info.inspect', version: 2, inputs: { input: bytes } });
void artifact;
// @ts-expect-error Unknown identities are not executable operations.
cube.execute({ operation: 'not.a.cube.operation', version: 1, inputs: { input: bytes } });
// @ts-expect-error Bytes require an explicitly typed buffer.
cube.runRecipe('', { message: { type: 'bytes', data: [0, 255] } });
// @ts-expect-error Named multi-input ports are required together.
cube.execute({ operation: 'text.concat', version: 1, inputs: { left: 'Cube' } });
// @ts-expect-error Real parameter schemas reject unknown names.
cube.execute({ operation: 'text.concat', version: 1, inputs: { left: '', right: '' }, parameters: { shell: true } });
// @ts-expect-error The Brainfuck operation requires its actual contract version.
cube.execute({ operation: 'esolang.brainfuck.execute', version: 1, inputs: { source: ',.', input: bytes } });
const rot8000: string = cube.execute({ operation: 'cipher.rot8000', version: 1, inputs: { text: 'A 😀' } }).text;
const paired: string = cube.execute({ operation: 'cipher.vatsyayana', version: 1, inputs: { text: 'Q' }, parameters: { pairs: [['Q','W']] } }).text;
const historical = cube.execute({ operation: 'cipher.great_cipher.decode', version: 1, inputs: { tokens: ['55','502'] } }).report;
const alternatives: readonly string[] = historical.units[0].alternatives;
void rot8000; void paired; void alternatives;
// @ts-expect-error A codebook uses explicitly segmented units, not joined plaintext.
cube.execute({ operation: 'cipher.great_cipher.encode', version: 1, inputs: { text: 'LesEnnemis' } });
// @ts-expect-error Vatsyayana requires an explicit pairing key.
cube.execute({ operation: 'cipher.vatsyayana', version: 1, inputs: { text: 'A' }, parameters: {} });

const alphabetTokens:readonly string[]=cube.execute({operation:'symbol.alphabet.encode',version:1,inputs:{units:['A','CH']},parameters:{profile:'aurebesh_ucsur_2016_v1'}}).tokens;
const alphabetReadings:readonly string[]=cube.execute({operation:'symbol.alphabet.decode',version:1,inputs:{tokens:['\ueb40']},parameters:{profile:'standard_galactic_ucsur_2019_v1'}}).readings[0].alternatives;
void alphabetTokens;void alphabetReadings;
// @ts-expect-error Named source profile is required.
cube.execute({operation:'symbol.alphabet.encode',version:1,inputs:{units:[]},parameters:{}});
// @ts-expect-error Unqualified display names are not profile IDs.
cube.execute({operation:'symbol.alphabet.encode',version:1,inputs:{units:[]},parameters:{profile:'Aurebesh'}});

const geometric:readonly string[]=cube.execute({operation:'symbol.alphabet.encode',version:1,inputs:{units:['a']},parameters:{profile:'betamaze_cliff_2006_v1'}}).tokens;
void geometric;

const hylian:readonly string[]=cube.execute({operation:'symbol.alphabet.decode',version:1,inputs:{tokens:['hylian:r3c5']},parameters:{profile:'hylian_skyward_dcode_v1'}}).readings[0].alternatives;
void hylian;
for(const profile of ['al_bhed_english_ffx_v1','sheikah_botw_dcode_v1','daedric_names_dcode_v1','futurama_alien1_dcode_v1','bill_cipher_dcode_v1','gnommish_disney_2020_v1'] as const) {
  const tokens:readonly string[]=cube.execute({operation:'symbol.alphabet.encode',version:1,inputs:{units:['A']},parameters:{profile}}).tokens;
  void tokens;
}
// @ts-expect-error Other fictional editions are not silently inferred.
cube.execute({operation:'symbol.alphabet.decode',version:1,inputs:{tokens:[]},parameters:{profile:'hylian_twilight_princess'}});

const substitutionReport=cube.execute({operation:'analysis.substitution.solve',version:1,inputs:{request:{profile:'observed_bijection_v1',alphabet:'ABCDEFGHIJKLMNOPQRSTUVWXYZ',ciphertext:'ABBA',outside:'preserve'}}}).report;
const keyCount:string|undefined=substitutionReport.candidates[0]?.key_count;
void keyCount;
const familyReport=cube.execute({operation:'analysis.family.suggest',version:1,inputs:{request:{profile:'ascii_classical_evidence_v1',text:'ABC'}}}).report;
const evidenceRule:'nonuniform_coincidence_v1'|'periodic_columns_v1'|undefined=familyReport.suggestions[0]?.rule;
void evidenceRule;
// @ts-expect-error The substitution profile is explicit.
cube.execute({operation:'analysis.substitution.solve',version:1,inputs:{request:{alphabet:'ABCDEFGHIJKLMNOPQRSTUVWXYZ',ciphertext:'ABBA',outside:'preserve'}}});
// @ts-expect-error Family guesses use finite reviewed rules, not arbitrary labels.
cube.execute({operation:'analysis.family.suggest',version:1,inputs:{request:{profile:'ascii_classical_evidence_v1',text:'ABC',rules:['detect_aes']}}});

const wheatstoneReport=cube.execute({operation:'cipher.wheatstone.encode',version:1,inputs:{text:'THE+QUARTER+',settings:{profile:'wheatstone_1879_v1',cipher_alphabet:'FBKSYRDLTZAGMUNHOVCIPWEJQX',initial_state:{plain_position:0,cipher_position:0},trace:true}}});
const wheatstonePosition:number=wheatstoneReport.final_state.plain_position;
const kryhaPosition:number=cube.execute({operation:'cipher.kryha.decode',version:1,inputs:{text:'H',settings:{profile:'kryha_callimahos_1973_v1',plain_alphabet:'ABCDEFGHIJKLMNOPQRSTUVWXYZ',cipher_alphabet:'HYDRAULICBEFGJKMNOPQSTVWXZ',initial_state:{rotation:0,selector:1}}}}).final_state.selector;
const albertiIndex:string=cube.execute({operation:'cipher.alberti.encode',version:1,inputs:{text:'A4',settings:{profile:'alberti_di_palma_2009_v1',initial_index:'c'}}}).final_index;
void wheatstonePosition;void kryhaPosition;void albertiIndex;
// @ts-expect-error The source-specific Kryha profile requires an explicit selector.
cube.execute({operation:'cipher.kryha.encode',version:1,inputs:{text:'A',settings:{profile:'kryha_callimahos_1973_v1',plain_alphabet:'ABCDEFGHIJKLMNOPQRSTUVWXYZ',cipher_alphabet:'ABCDEFGHIJKLMNOPQRSTUVWXYZ',initial_state:{rotation:0}}}});

const lorenzSettings={profile:'lorenz_sz42b_v1' as const,chi:['0'.repeat(41),'0'.repeat(31),'0'.repeat(29),'0'.repeat(26),'0'.repeat(23)] as const,psi:['0'.repeat(43),'0'.repeat(47),'0'.repeat(51),'0'.repeat(53),'0'.repeat(59)] as const,mu61:'1'.repeat(61),mu37:'0'.repeat(37),plaintext_limitation:true,initial_state:{chi:[0,0,0,0,0] as const,psi:[0,0,0,0,0] as const,mu61:0,mu37:0,chi2_previous:false,psi1_previous:false,plain5_previous:[false,false] as const}};
const lorenz=cube.execute({operation:'cipher.lorenz.encode',version:1,inputs:{codes:[0,31],settings:lorenzSettings}});
const lorenzCodes:readonly number[]=lorenz.codes;
const previousPlainBit:boolean=lorenz.final_state.plain5_previous[0];
void lorenzCodes;void previousPlainBit;
// @ts-expect-error All twelve wheel settings and delayed history are required.
cube.execute({operation:'cipher.lorenz.encode',version:1,inputs:{codes:[],settings:{profile:'lorenz_sz40_v1'}}});

const hagelin=cube.execute({operation:'cipher.hagelin.encode',version:1,inputs:{text:'ABC',settings:{profile:'c36_fixed25_bouch_v1',pins:['0'.repeat(25),'0'.repeat(23),'0'.repeat(21),'0'.repeat(19),'0'.repeat(17)] as const,initial_state:[0,0,0,0,0] as const,slide:0}}});
const hagelinText:string=hagelin.text;
const hagelinState:readonly number[]=hagelin.final_state;
void hagelinText;void hagelinState;

const t52abSettings={profile:'siemens_t52ab_configured_v1' as const,wheel_set_id:'synthetic-types',cam_patterns:['1'.repeat(47),'1'.repeat(53),'1'.repeat(59),'1'.repeat(61),'1'.repeat(64),'1'.repeat(65),'1'.repeat(67),'1'.repeat(69),'1'.repeat(71),'1'.repeat(73)] as const,wheel_order:[0,1,2,3,4,5,6,7,8,9] as const,socket_pairs:[[1,3],[2,10],[4,5],[6,7],[8,9]] as const,initial_state:[0,0,0,0,0,0,0,0,0,0] as const};
const t52ab=cube.execute({operation:'cipher.t52ab.encode',version:1,inputs:{codes:[0,31],settings:t52abSettings}});
const t52abCodes:readonly number[]=t52ab.codes;
const t52abState:readonly number[]=t52ab.final_state;
void t52abCodes;void t52abState;

const nemaSettings={profile:'nema_model45_operational_v1' as const,rotors:['A','B','C','D'] as const,drive_wheels:[12,13,14,15] as const,initial_state:{windows:'MQQPZQSOEV'}};
const nema=cube.execute({operation:'cipher.nema.encode',version:1,inputs:{text:'A'.repeat(27),settings:nemaSettings}});
const nemaText:string=nema.text;
const nemaWindows:string=nema.final_state.windows;
void nemaText;void nemaWindows;

const typexSettings={"profile":"typex_mk22_configured_v1","wheel_set_id":"rmsk2-SP02390-interoperability","rotors":[{"wiring":"RFNVBKTIHXQGCWAEOLSMPYDZUJ","reversed":false,"id":"A"},{"wiring":"OLTGENZUJDIBYPSAFWRQMCXKHV","reversed":false,"id":"B"},{"wiring":"TWBHQDURMLNIEAKSVOYCJGXFPZ","reversed":false,"id":"C"},{"wiring":"LYUMXSFBPZONKJCEQIATGWRHDV","reversed":false,"id":"D"},{"wiring":"KGBTYSOAIVXCJPRQZNHLFWUEMD","reversed":false,"id":"E"}],"ring_settings":"AAAAA","entry_wiring":"JWULCMNOHPQZYXIRADKEGVBTSF","plugboard":"ABCDEFGHIJKLMNOPQRSTUVWXYZ","reflector":"RYUHQSLDXPNGOKMJEAFWCZTIBV","initial_state":{"windows":"AAAAA"},"trace":true,"turnover_windows":["FMSZ","FMSZ"]} as const;
const typex=cube.execute({operation:'cipher.typex.encode',version:1,inputs:{text:"QWERTYUIOPASDFGHJKLXCBNMZQWERTYUIOPASDFGHJKLXCNMVA",settings:typexSettings}});
const typexText:string=typex.text;
const typexWindows:string=typex.final_state.windows;
void typexText;void typexWindows;

const sigabaSettings={"profile":"sigaba_csp889_v1","cipher_rotors":[{"id":0,"reversed":false},{"id":1,"reversed":false},{"id":2,"reversed":true},{"id":3,"reversed":false},{"id":4,"reversed":false}],"control_rotors":[{"id":5,"reversed":false},{"id":6,"reversed":false},{"id":7,"reversed":true},{"id":8,"reversed":false},{"id":9,"reversed":false}],"index_rotors":[{"id":0,"reversed":false},{"id":1,"reversed":false},{"id":2,"reversed":true},{"id":3,"reversed":false},{"id":4,"reversed":false}],"initial_state":{"cipher_windows":"LJQMJ","control_windows":"KOOON","index_windows":"09000"},"trace":true} as const;
const sigaba=cube.execute({operation:'cipher.sigaba.encode',version:1,inputs:{text:"DIESZISTZEINZTOLLERZTESTZFUERZDIEZSIGABAZPUNKTZDIEZAMISZHABENZDAMALSZGLATTZMITZLEERXEICHENZVERSCHLUESSELT",settings:sigabaSettings}});
const sigabaText:string=sigaba.text;
const sigabaState:string=sigaba.final_state.cipher_windows;
void sigabaText;void sigabaState;

const kl7Settings={"profile":"kl7_rijmenants_v1","rotors":["A","B","C","L","D","E","F","G"],"notch_rings":[1,2,3,4,5,6,7],"notch_offsets":[14,0,0,0,0,0,0],"initial_state":{"core_positions":[34,0,1,16,1,1,1,1]},"trace":true} as const;
const kl7=cube.execute({operation:'cipher.kl7.encode',version:1,inputs:{text:"HALLOZDIESZISTZWIEDERZEINZTESTZVVVZ",settings:kl7Settings}});
const kl7Text:string=kl7.text;
const kl7State:readonly number[]=kl7.final_state.core_positions;
void kl7Text;void kl7State;

const fialkaSettings={"profile":"fialka_m125_6k_proton_i_v1","rotor_order":[1,2,3,4,5,6,7,8,9,10],"ring_offsets":[0,0,0,0,0,0,0,0,0,0],"punch_card":[0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29],"initial_state":{"rotor_positions":[0,1,2,3,4,5,6,7,8,9]},"trace":true} as const;
const fialka=cube.execute({operation:'cipher.fialka.encode',version:1,inputs:{codes:[5, 18, 25, 5, 5, 18, 25, 5, 5, 18, 25, 5, 5, 18, 25, 5],settings:fialkaSettings}});
const fialkaResult:readonly number[]=fialka.codes;const fialkaState:readonly number[]=fialka.final_state.rotor_positions;void fialkaResult;void fialkaState;

const redSettings={"profile":"red_type_a_vigenere_v1","alphabet":"LZVEYKWIHQPSOXMRDGFBUNAJCT","pins":"11110111111111111110111111111101101111111111111","direction":"direct","initial_state":{"breakwheel":38,"sixes":0,"twenties":10},"trace":true} as const;
const red=cube.execute({operation:'cipher.red.encode',version:1,inputs:{text:"JKTRYVLBZWDVJDOLVQDZ",settings:redSettings}});
const redResult:string=red.text;const redState:number=red.final_state.breakwheel;void redResult;void redState;

const purpleSettings={"profile":"purple_type_b_v1","alphabet":"NOKTYUXEQLHBRMPDICJASVWGZF","fast_switch":2,"middle_switch":3,"initial_state":{"switch_positions":[8,0,23,5]},"trace":true} as const;
const purple=cube.execute({operation:'cipher.purple.encode',version:1,inputs:{text:"FOVTATAKIDASINIMUIMINOMOXIWOIRUBESIFYXXFCKZZR",settings:purpleSettings}});
const purpleResult:string=purple.text;const purpleState:readonly number[]=purple.final_state.switch_positions;void purpleResult;void purpleState;

const rawBlock: Uint8Array=cube.execute({operation:'cipher.block.encrypt_blocks',version:1,inputs:{input:new Uint8Array(8)},parameters:{profile:'des_fips46_v1',key_hex:'0113b970fd34f2ce'}}).output;
const rc2Block: Uint8Array=cube.execute({operation:'cipher.block.decrypt_blocks',version:1,inputs:{input:new Uint8Array(8)},parameters:{profile:'rc2_rfc2268_v1',key_hex:'88',effective_key_bits:64}}).output;
void rawBlock;void rc2Block;
// @ts-expect-error RC2 requires an explicit effective bit count.
cube.execute({operation:'cipher.block.encrypt_blocks',version:1,inputs:{input:new Uint8Array(8)},parameters:{profile:'rc2_rfc2268_v1',key_hex:'88'}});
// @ts-expect-error DES does not accept an RC2 effective-bit field.
cube.execute({operation:'cipher.block.encrypt_blocks',version:1,inputs:{input:new Uint8Array(8)},parameters:{profile:'des_fips46_v1',key_hex:'0113b970fd34f2ce',effective_key_bits:64}});
// @ts-expect-error Family names cannot guess exact profiles.
cube.execute({operation:'cipher.block.encrypt_blocks',version:1,inputs:{input:new Uint8Array(8)},parameters:{profile:'DES',key_hex:'0113b970fd34f2ce'}});

const speck48: Uint8Array=cube.execute({operation:'cipher.block.encrypt_blocks',version:1,inputs:{input:new Uint8Array(6)},parameters:{profile:'speck48_72_be_v1',key_hex:'1211100a0908020100'}}).output;
const rijndael160: Uint8Array=cube.execute({operation:'cipher.block.encrypt_blocks',version:1,inputs:{input:new Uint8Array(20)},parameters:{profile:'rijndael_160_v1',key_hex:'00'.repeat(20)}}).output;
const gostTest: Uint8Array=cube.execute({operation:'cipher.block.decrypt_blocks',version:1,inputs:{input:new Uint8Array(8)},parameters:{profile:'gost28147_test_le_v1',key_hex:'00'.repeat(32)}}).output;
void [speck48,rijndael160,gostTest];

const skinnyFullTweakey: Uint8Array = cube.execute({operation:'cipher.block.encrypt_blocks',version:1,inputs:{input:new Uint8Array(16)},parameters:{profile:'skinny128_384_v1',key_hex:'00'.repeat(48)}}).output;
const saferExplicitRounds: Uint8Array = cube.execute({operation:'cipher.block.decrypt_blocks',version:1,inputs:{input:new Uint8Array(8)},parameters:{profile:'safer_sk64_8_v1',key_hex:'00'.repeat(8)}}).output;
const clefia256: Uint8Array = cube.execute({operation:'cipher.block.encrypt_blocks',version:1,inputs:{input:new Uint8Array(16)},parameters:{profile:'clefia_rfc6114_v1',key_hex:'00'.repeat(32)}}).output;
void [skinnyFullTweakey, saferExplicitRounds, clefia256];

const craftTweak:Uint8Array=cube.execute({operation:'cipher.block.encrypt_blocks',version:1,inputs:{input:new Uint8Array(8)},parameters:{profile:'craft_2020_v1',key_hex:'00'.repeat(16),tweak_hex:'00'.repeat(8)}}).output;
// @ts-expect-error CRAFT requires an explicit tweak
cube.execute({operation:'cipher.block.encrypt_blocks',version:1,inputs:{input:new Uint8Array(8)},parameters:{profile:'craft_2020_v1',key_hex:'00'.repeat(16)}});
// @ts-expect-error other profiles forbid a tweak
cube.execute({operation:'cipher.block.encrypt_blocks',version:1,inputs:{input:new Uint8Array(8)},parameters:{profile:'idea_v1',key_hex:'00'.repeat(16),tweak_hex:'00'.repeat(8)}});
void craftTweak;

const xxteaWords: Uint8Array=cube.execute({operation:'cipher.xxtea.encrypt_words',version:1,inputs:{input:new Uint8Array(12)},parameters:{key_hex:'00'.repeat(16)}}).output;
const xxteaBack: Uint8Array=cube.execute({operation:'cipher.xxtea.decrypt_words',version:1,inputs:{input:xxteaWords},parameters:{key_hex:'00'.repeat(16)}}).output;
void xxteaBack;

const referenceBytes:Uint8Array=cube.execute({operation:'cipher.stream.encrypt',version:1,inputs:{input:new Uint8Array(16)},parameters:{profile:'rc4_rfc6229_v1',key_hex:'0102030405',nonce_hex:''}}).output;
void referenceBytes;
// @ts-expect-error A nonce is explicit even for a profile whose nonce is empty.
cube.execute({operation:'cipher.stream.encrypt',version:1,inputs:{input:new Uint8Array()},parameters:{profile:'rc4_rfc6229_v1',key_hex:'00'}});
// @ts-expect-error RC4-drop requires its explicit skip count.
cube.execute({operation:'cipher.stream.encrypt',version:1,inputs:{input:new Uint8Array()},parameters:{profile:'rc4_drop_v1',key_hex:'00',nonce_hex:''}});
// @ts-expect-error HC-256 does not accept an RC4 skip setting.
cube.execute({operation:'cipher.stream.encrypt',version:1,inputs:{input:new Uint8Array()},parameters:{profile:'hc256_wu2004_v1',key_hex:'00',nonce_hex:'00',discard_bytes:0}});

const spritzBytes:Uint8Array=cube.execute({operation:'cipher.stream.decrypt',version:1,inputs:{input:new Uint8Array(7)},parameters:{profile:'spritz_rs2014_add_iv_v1',key_hex:'414243',nonce_hex:''}}).output;
const vmpcBytes:Uint8Array=cube.execute({operation:'cipher.stream.encrypt',version:1,inputs:{input:new Uint8Array(7)},parameters:{profile:'vmpc_ksa3_iv_v1',key_hex:'00'.repeat(16),nonce_hex:'00'.repeat(16)}}).output;
void [spritzBytes,vmpcBytes];
const sosemanukBytes:Uint8Array=cube.execute({operation:'cipher.stream.encrypt',version:1,inputs:{input:new Uint8Array(7)},parameters:{profile:'sosemanuk_estream_le_v1',key_hex:'00'.repeat(16),nonce_hex:'00'.repeat(16)}}).output;
const strumokBytes:Uint8Array=cube.execute({operation:'cipher.stream.encrypt',version:1,inputs:{input:new Uint8Array(7)},parameters:{profile:'strumok512_dstu8845_le_v1',key_hex:'00'.repeat(64),nonce_hex:'00'.repeat(32)}}).output;
const panamaBytes:Uint8Array=cube.execute({operation:'cipher.stream.decrypt',version:1,inputs:{input:new Uint8Array(7)},parameters:{profile:'panama_1998_le_iv256_v1',key_hex:'00'.repeat(32),nonce_hex:'00'.repeat(32)}}).output;
void [sosemanukBytes,strumokBytes,panamaBytes];
// @ts-expect-error A VMPC profile forbids RC4-drop settings.
cube.execute({operation:'cipher.stream.encrypt',version:1,inputs:{input:new Uint8Array()},parameters:{profile:'vmpc_zoltak2004_iv_v1',key_hex:'00'.repeat(16),nonce_hex:'00'.repeat(16),discard_bytes:0}});

for (const profile of ['snow20_128_be_v1','snow20_256_be_v1','snow3g_sage11_words_be_v1','zuc128_3gpp16_be_v1','sober128_rose2003_le_iv32_v1'] as const) {
 const output:Uint8Array=cube.execute({operation:'cipher.stream.encrypt',version:1,inputs:{input:new Uint8Array()},parameters:{profile,key_hex:'00'.repeat(16),nonce_hex:'00'.repeat(profile==='sober128_rose2003_le_iv32_v1'?4:16)}}).output;
 void output;
}

for (const profile of ['seal3_be_l32768_v1','seal3_le_l32768_v1','ffcsr_h_2005_iv80_be_v1','lex_v2_estream128_le_iv_words_v1'] as const) {
 const output:Uint8Array=cube.execute({operation:'cipher.stream.decrypt',version:1,inputs:{input:new Uint8Array()},parameters:{profile,key_hex:'00'.repeat(20),nonce_hex:'00'.repeat(4)}}).output;
 void output;
}

for (const profile of ['decim_v2_estream64_lsb_v1','cryptmt3_256_256_le_v1'] as const) {
 const output:Uint8Array=cube.execute({operation:'cipher.stream.encrypt',version:1,inputs:{input:new Uint8Array()},parameters:{profile,key_hex:'00'.repeat(profile==='decim_v2_estream64_lsb_v1'?10:32),nonce_hex:'00'.repeat(profile==='decim_v2_estream64_lsb_v1'?8:32)}}).output;
 void output;
}

for (const profile of ['mickey20_estream_msb_v1','grain128a_skew2011_decimated_msb_v1','a51_gsm_count22_be_key_msb_v1','a52_gsm_count22_be_key_msb_v1','a53_gsm_count22_be_key_msb_v1','a54_gsm_count22_be_key_msb_v1','e0_core54_session128_lsb_v1'] as const) {
 const material={profile,key_hex:'00'.repeat(16),nonce_hex:'00'.repeat(12),data_bits:1};
 const output:Uint8Array=profile==='mickey20_estream_msb_v1'?cube.execute({operation:'cipher.stream.encrypt',version:1,inputs:{input:new Uint8Array([128])},parameters:{...material,profile,nonce_bits:80}}).output:cube.execute({operation:'cipher.stream.encrypt',version:1,inputs:{input:new Uint8Array([128])},parameters:{...material,profile}}).output;
 void output;
}
// @ts-expect-error Packed MICKEY requires an explicit IV bit count.
cube.execute({operation:'cipher.stream.encrypt',version:1,inputs:{input:new Uint8Array()},parameters:{profile:'mickey20_estream_msb_v1',key_hex:'00'.repeat(10),nonce_hex:'',data_bits:0}});
// @ts-expect-error A GSM profile requires its exact packed data bit count.
cube.execute({operation:'cipher.stream.encrypt',version:1,inputs:{input:new Uint8Array()},parameters:{profile:'a51_gsm_count22_be_key_msb_v1',key_hex:'00'.repeat(8),nonce_hex:'000000'}});

const authenticatedSettings={profile:'grain128a_skew2011_msb_v1' as const,key_hex:'00'.repeat(16),nonce_hex:'00'.repeat(12),data_bits:0,tag_bits:32};
const authenticatedStream=cube.execute({operation:'cipher.stream.auth.encrypt',version:1,inputs:{input:new Uint8Array()},parameters:authenticatedSettings});
const detachedTag:Uint8Array=authenticatedStream.tag;
const authenticatedPlaintext:Uint8Array=cube.execute({operation:'cipher.stream.auth.decrypt',version:1,inputs:{input:authenticatedStream.output,tag:detachedTag},parameters:authenticatedSettings}).output;
void authenticatedPlaintext;
// @ts-expect-error Detached authenticated decryption requires its tag port.
cube.execute({operation:'cipher.stream.auth.decrypt',version:1,inputs:{input:new Uint8Array()},parameters:authenticatedSettings});
// @ts-expect-error The tag is exact bytes, not hexadecimal text.
cube.execute({operation:'cipher.stream.auth.decrypt',version:1,inputs:{input:new Uint8Array(),tag:'d6401a29'},parameters:authenticatedSettings});

const aesModeOutput:Uint8Array=cube.execute({operation:'cipher.aes.mode.encrypt',version:1,inputs:{input:new Uint8Array()},parameters:{mode:'cbc',padding:'pkcs7',key_hex:'00'.repeat(16),iv_hex:'24'.repeat(16)}}).output;
void aesModeOutput;
// @ts-expect-error ECB/CBC padding is mandatory
cube.execute({operation:'cipher.aes.mode.encrypt',version:1,inputs:{input:new Uint8Array()},parameters:{mode:'cbc',key_hex:'00'.repeat(16),iv_hex:'24'.repeat(16)}});

const aeadSettings={profile:'aes128_gcm' as const,key_hex:'00'.repeat(16),nonce_hex:'00'.repeat(12)};
const aeadCipher=cube.execute({operation:'cipher.aead.encrypt',version:1,inputs:{input:new Uint8Array(),aad:new Uint8Array()},parameters:aeadSettings});
const aeadTag:Uint8Array=aeadCipher.tag;
const aeadPlain:Uint8Array=cube.execute({operation:'cipher.aead.decrypt',version:1,inputs:{input:aeadCipher.output,aad:new Uint8Array(),tag:aeadTag},parameters:aeadSettings}).output;
void aeadPlain;
// @ts-expect-error associated data is a required exact byte port
cube.execute({operation:'cipher.aead.encrypt',version:1,inputs:{input:new Uint8Array()},parameters:aeadSettings});
// @ts-expect-error no implicit nonce
cube.execute({operation:'cipher.aead.encrypt',version:1,inputs:{input:new Uint8Array(),aad:new Uint8Array()},parameters:{profile:'aes128_gcm',key_hex:'00'.repeat(16)}});
// @ts-expect-error exact supported profile names only
cube.execute({operation:'cipher.aead.encrypt',version:1,inputs:{input:new Uint8Array(),aad:new Uint8Array()},parameters:{profile:'guess',key_hex:'00'.repeat(16),nonce_hex:'00'.repeat(12)}});
const sivOutput=cube.execute({operation:'cipher.aes.siv.encrypt',version:1,inputs:{input:new Uint8Array(),aad_components:[[1,2],[]]},parameters:{profile:'aes128_siv_cmac_nonce_free',key_hex:'00'.repeat(32)}});
const sivTag:Uint8Array=sivOutput.tag;
void sivTag;
// @ts-expect-error SIV nonce-free parameters forbid nonce fields
cube.execute({operation:'cipher.aes.siv.encrypt',version:1,inputs:{input:new Uint8Array(),aad_components:[]},parameters:{profile:'aes128_siv_cmac_nonce_free',key_hex:'00'.repeat(32),nonce_hex:'00'.repeat(16)}});

const xtsBytes:Uint8Array=cube.execute({operation:'cipher.aes.mode.encrypt',version:1,inputs:{input:new Uint8Array(17)},parameters:{mode:'xts_aes256',key_hex:'42'.repeat(32)+'24'.repeat(32),tweak_hex:'00'.repeat(16)}}).output;
void xtsBytes;
// @ts-expect-error storage requires an explicit tweak, not a CBC IV
cube.execute({operation:'cipher.aes.mode.encrypt',version:1,inputs:{input:new Uint8Array(16)},parameters:{mode:'xts_aes128',key_hex:'42'.repeat(16)+'24'.repeat(16),iv_hex:'00'.repeat(16)}});
// @ts-expect-error CTS forbids a padding choice
cube.execute({operation:'cipher.aes.mode.encrypt',version:1,inputs:{input:new Uint8Array(16)},parameters:{mode:'cbc_cs3',key_hex:'42'.repeat(16),iv_hex:'24'.repeat(16),padding:'pkcs7'}});

// @ts-expect-error AES modes always require explicit private settings
cube.execute({operation:'cipher.aes.mode.encrypt',version:1,inputs:{input:new Uint8Array()}});

const wrappedKey:Uint8Array=cube.execute({operation:'cipher.aes.key_wrap.wrap',version:1,inputs:{input:new Uint8Array([1])},parameters:{profile:'aes_kwp_rfc5649',key_hex:'42'.repeat(16)}}).output;
const unwrappedKey:Uint8Array=cube.execute({operation:'cipher.aes.key_wrap.unwrap',version:1,inputs:{input:wrappedKey},parameters:{profile:'aes_kwp_rfc5649',key_hex:'42'.repeat(16)}}).output;
void unwrappedKey;
// @ts-expect-error a wrapping profile and KEK are always required
cube.execute({operation:'cipher.aes.key_wrap.wrap',version:1,inputs:{input:new Uint8Array([1])}});

cube.execute({operation:'cipher.fpe.encrypt',version:1,inputs:{input:[0,1,2,3,4,5]},parameters:{profile:'ff1_sp800_38g_integer',radix:10,key_hex:'00'.repeat(16),tweak_hex:''}});
// @ts-expect-error required exact FPE radix and tweak cannot be omitted
cube.execute({operation:'cipher.fpe.encrypt',version:1,inputs:{input:[0,1,2,3,4,5]},parameters:{profile:'ff1_sp800_38g_integer',key_hex:'00'.repeat(16)}});

cube.execute({operation:'cipher.openssl.decrypt',version:1,inputs:{input:new Uint8Array()},parameters:{profile:'aes128_cbc_pkcs7_pbkdf2_sha256_salt8',password_hex:'',iterations:10000}});
// @ts-expect-error an OpenSSL password is required
cube.execute({operation:'cipher.openssl.decrypt',version:1,inputs:{input:new Uint8Array()},parameters:{profile:'aes128_cbc_pkcs7_evp_md5'}});

// @ts-expect-error PBKDF2 cost must be explicit
cube.execute({operation:'cipher.openssl.decrypt',version:1,inputs:{input:new Uint8Array()},parameters:{profile:'aes128_cbc_pkcs7_pbkdf2_sha256_salt8',password_hex:''}});
// @ts-expect-error EVP_BytesToKey does not accept an iteration override
cube.execute({operation:'cipher.openssl.decrypt',version:1,inputs:{input:new Uint8Array()},parameters:{profile:'aes128_cbc_pkcs7_evp_md5',password_hex:'',iterations:1}});

cube.execute({operation:'cipher.age.decrypt',version:1,inputs:{input:new Uint8Array()},parameters:{profile:'age_v1_x25519_binary',identity:'private caller identity'}});
// @ts-expect-error a private identity is required
cube.execute({operation:'cipher.age.decrypt',version:1,inputs:{input:new Uint8Array()},parameters:{profile:'age_v1_x25519_binary'}});

const sharedEcdh:Uint8Array=cube.execute({operation:'crypto.ecdh.agree',version:1,inputs:{input:new Uint8Array(32)},parameters:{profile:'x25519_rfc7748',private_key_hex:'77'.repeat(32)}}).output;void sharedEcdh;
// @ts-expect-error Curve selection is required.
cube.execute({operation:'crypto.ecdh.agree',version:1,inputs:{input:new Uint8Array(32)},parameters:{private_key_hex:'77'.repeat(32)}});
// @ts-expect-error Private key material is required.
cube.execute({operation:'crypto.ecdh.agree',version:1,inputs:{input:new Uint8Array(32)},parameters:{profile:'p256_sec1_raw'}});
// @ts-expect-error Unsupported curves are not inferred.
cube.execute({operation:'crypto.ecdh.agree',version:1,inputs:{input:new Uint8Array(32)},parameters:{profile:'secp256k1',private_key_hex:'77'.repeat(32)}});

const rsaCipher:Uint8Array=cube.execute({operation:'cipher.rsa.oaep.encrypt',version:1,inputs:{input:new Uint8Array(),key:new Uint8Array()},parameters:{profile:'rsa_oaep_sha256_mgf1_sha256_cfrg10',key_format:'spki_der'}}).output;void rsaCipher;
// @ts-expect-error RSA encryption requires an explicit SPKI public key format.
cube.execute({operation:'cipher.rsa.oaep.encrypt',version:1,inputs:{input:new Uint8Array(),key:new Uint8Array()},parameters:{profile:'rsa_oaep_sha256_mgf1_sha256_cfrg10',key_format:'pkcs8_der'}});
// @ts-expect-error The legacy decrypt-only profile has no OAEP label parameter.
cube.execute({operation:'cipher.rsa.pkcs1_v1_5.decrypt',version:1,inputs:{input:new Uint8Array(),key:new Uint8Array()},parameters:{profile:'rsaes_pkcs1_v1_5_implicit_rejection_cfrg10',key_format:'pkcs8_der',label_hex:''}});
// @ts-expect-error A binary key input is required.
cube.execute({operation:'cipher.rsa.oaep.decrypt',version:1,inputs:{input:new Uint8Array()},parameters:{profile:'rsa_oaep_sha256_mgf1_sha256_cfrg10',key_format:'pkcs8_der'}});

// Finite-field DH consumes a separate private key byte port.
cube.execute({operation:'crypto.dh.agree',version:1,inputs:{input:new Uint8Array(256),key:new Uint8Array(32)},parameters:{profile:'ffdhe2048_rfc7919_raw'}});
// @ts-expect-error DH private material must be provided as a separate byte port.
cube.execute({operation:'crypto.dh.agree',version:1,inputs:{input:new Uint8Array(256)},parameters:{profile:'ffdhe2048_rfc7919_raw'}});
// @ts-expect-error Arbitrary/weak groups are unavailable.
cube.execute({operation:'crypto.dh.agree',version:1,inputs:{input:new Uint8Array(256),key:new Uint8Array(32)},parameters:{profile:'modp1024'}});

cube.execute({operation:'cipher.sm2.encrypt',version:1,inputs:{input:new Uint8Array([1]),key:new Uint8Array(65)},parameters:{profile:'sm2_sm3_der'}});
// @ts-expect-error SM2 requires an exact representation; format guessing is unavailable.
cube.execute({operation:'cipher.sm2.decrypt',version:1,inputs:{input:new Uint8Array(98),key:new Uint8Array(32)},parameters:{profile:'auto'}});

cube.execute({operation:'cipher.ies.encrypt',version:1,inputs:{input:new Uint8Array([1]),key:new Uint8Array(65)},parameters:{profile:'ecies_p256_bc183_sha256_kdf2_hmac256',derivation_hex:'',encoding_hex:'0102'}});
// @ts-expect-error HPKE is a distinct suite and cannot be selected as an IES alias.
cube.execute({operation:'cipher.ies.decrypt',version:1,inputs:{input:new Uint8Array(98),key:new Uint8Array(32)},parameters:{profile:'hpke'}});

cube.execute({operation:'cipher.elgamal.encrypt',version:1,inputs:{input:new Uint8Array(256),key:new Uint8Array(256)},parameters:{profile:'elgamal_ffdhe2048_raw_v1'}});
cube.execute({operation:'cipher.cramer_shoup.decrypt',version:1,inputs:{input:new Uint8Array(1024),key:new Uint8Array(1280)},parameters:{profile:'cramer_shoup_ffdhe2048_sha256_raw_v1',label_hex:'00ff'}});
// @ts-expect-error ElGamal does not accept the Cramer-Shoup label parameter.
cube.execute({operation:'cipher.elgamal.encrypt',version:1,inputs:{input:new Uint8Array(256),key:new Uint8Array(256)},parameters:{profile:'elgamal_ffdhe2048_raw_v1',label_hex:''}});

const rabinRoots:ReadonlyArray<ReadonlyArray<string>>=cube.execute({operation:'cipher.rabin.decrypt',version:1,inputs:{tokens:['15'],key:new Uint8Array(20)},parameters:{profile:'rabin_blum_reference_v1'}}).candidates;
void rabinRoots;
cube.execute({operation:'cipher.goldwasser_micali.encrypt',version:1,inputs:{tokens:['0','1'],key:new Uint8Array(20)},parameters:{profile:'goldwasser_micali_reference_v1',max_work:10000,max_memory_bytes:1048576}});
// @ts-expect-error Exact reference integers use strings, never rounded numeric tokens.
cube.execute({operation:'cipher.benaloh.encrypt',version:1,inputs:{tokens:[1],key:new Uint8Array(20)},parameters:{profile:'benaloh_prime_r_reference_v1'}});

const kemParameters = {profile: 'ml_kem_768_fips203'} as const;
const mlKemKeys = cube.execute({operation:'crypto.ml_kem.keygen',version:1,inputs:{},parameters:kemParameters});
const mlKemEnvelope = cube.execute({operation:'crypto.ml_kem.encapsulate',version:1,inputs:{public_key:mlKemKeys.public_key},parameters:kemParameters});
const mlKemShared: Uint8Array = cube.execute({operation:'crypto.ml_kem.decapsulate',version:1,inputs:{ciphertext:mlKemEnvelope.ciphertext,private_key:mlKemKeys.private_key},parameters:kemParameters}).shared_secret;
void mlKemShared;
// @ts-expect-error ML-KEM ciphertext transport requires bytes.
cube.execute({operation:'crypto.ml_kem.decapsulate',version:1,inputs:{ciphertext:'deadbeef',private_key:mlKemKeys.private_key},parameters:kemParameters});

const kyberShared: Uint8Array = cube.execute({operation:'crypto.kyber.decapsulate',version:1,inputs:{ciphertext:new Uint8Array(768),private_key:new Uint8Array(1632)},parameters:{profile:'kyber512_round3_shake'}}).shared_secret;
void kyberShared;
// @ts-expect-error Final ML-KEM parameters cannot select a historical Kyber profile.
cube.execute({operation:'crypto.kyber.decapsulate',version:1,inputs:{ciphertext:new Uint8Array(768),private_key:new Uint8Array(1632)},parameters:{profile:'ml_kem_512_fips203'}});

const bfvCiphertext: Uint8Array = cube.execute({
    operation: 'cipher.bfv.add',
    version: 1,
    inputs: {left: new Uint8Array(16388), right: new Uint8Array(16388)},
    parameters: {profile: 'bfv_seal412_degree1024_t17_raw_v1'},
}).ciphertext;
const negatedBoolean: Uint8Array = cube.execute({
    operation: 'cipher.tfhe.not',
    version: 1,
    inputs: {ciphertext: new Uint8Array(3228)},
    parameters: {profile: 'tfhe_rs182_boolean_default_lwe805_raw_v1'},
}).ciphertext;
void [bfvCiphertext, negatedBoolean];

const paillierCiphertext: Uint8Array = cube.execute({
    operation: 'cipher.paillier.add',
    version: 1,
    inputs: {left: new Uint8Array(512), right: new Uint8Array(512), public_modulus: new Uint8Array(256)},
    parameters: {profile: 'paillier_g_n_plus_1_be_v1'},
}).ciphertext;
const regevBit: Uint8Array = cube.execute({
    operation: 'cipher.regev.decrypt',
    version: 1,
    inputs: {input: new Uint8Array(5), private_key: new Uint8Array(4)},
    parameters: {profile: 'regev_educational_n4_m16_q97'},
}).output;
void [paillierCiphertext, regevBit];

const packedRepresentation = cube.execute({
  operation: 'binary.pack_bits', version: 1, inputs: {data: Uint8Array.of(1)},
  parameters: {bit_order: 'lsb', tail: 'pad_zero'},
});
cube.execute({
  operation: 'binary.unpack_bits', version: 1, inputs: {data: packedRepresentation.output},
  parameters: {bit_order: 'lsb', valid_bits: packedRepresentation.valid_bits},
});
cube.execute({
  operation: 'hash.noncrypto', version: 1,
  inputs: {input: Uint8Array.of(0, 255)}, parameters: {profile: 'xxh64', seed: '18446744073709551615'},
});
cube.execute({
  operation: 'binary.reed_solomon.decode', version: 1,
  inputs: {blocks: [{codeword: {base64: 'AQID'}, erasures: [1]}]},
  parameters: {field: {profile: 'qr-rs-gf256'}, parity_bytes: 2},
});
// @ts-expect-error fixed integer signedness is required
cube.execute({operation: 'binary.fixed_integer.encode', version: 1, inputs: {values: [42]}, parameters: {bits: 64, byte_order: 'little'}});

const tokens = cube.execute({
  operation: 'binary.lz77.encode', version: 1, inputs: {data: Uint8Array.of(65, 65, 65, 65)}, parameters: {window: 1024},
}).tokens;
const expanded: Uint8Array = cube.execute({
  operation: 'binary.lz77.decode', version: 1, inputs: {tokens}, parameters: {window: 1024},
}).output;
const riffWidth: number = cube.execute({
  operation: 'file.webp.inspect', version: 1, inputs: {data: expanded},
}).report.width;
const entropyWire: Uint8Array = cube.execute({
  operation: 'binary.entropy.encode', version: 1,
  inputs: {data: expanded, frequencies: [{symbol: 65, count: '1'}]}, parameters: {profile: 'range32'},
}).output;
void [riffWidth, entropyWire];
// @ts-expect-error Raw LZ4 blocks need their exact decoded length.
cube.execute({operation: 'binary.lz4.decode', version: 1, inputs: {data: expanded}, parameters: {mode: 'block'}});

const midiValue: Uint8Array = cube.execute({
  operation: 'midi.vlq.encode', version: 1, inputs: {input: 268435455},
}).output;
const midiBytesConsumed: number | string = cube.execute({
  operation: 'midi.vlq.decode', version: 1, inputs: {input: midiValue},
}).output.consumed;
const fftReal: number = cube.execute({
  operation: 'audio.signal.fft', version: 1, inputs: {input: {real: [1, 0]}},
  parameters: {direction: 'forward'},
}).output.values[0].re;
void [midiBytesConsumed, fftReal];
// @ts-expect-error MIDI byte ports require a Uint8Array.
cube.execute({operation: 'midi.vlq.decode', version: 1, inputs: {input: 'g2A='}});

const cobsWire: Uint8Array = cube.execute({
  operation: 'binary.cobs.encode', version: 1,
  inputs: { input: Uint8Array.of(0) }, parameters: { delimited: true },
}).output;
void cobsWire;

const unixCounts: readonly (string | number)[] = cube.execute({
  operation: 'text.timestamp.to_unix', version: 1,
  inputs: { items: ['2026-11-29T00:00:00Z'] }, parameters: { unit: 'nanoseconds' },
}).values;
void unixCounts;

// @ts-expect-error URL processing requires a named grammar.
cube.execute({ operation: 'web.uri.parse', version: 1, inputs: { input: 'https://example.org/' } });

// @ts-expect-error SMS parsing requires an explicit SMSC prefix policy.
cube.execute({ operation: 'binary.sms.decode', version: 1, inputs: { input: Uint8Array.of(0) } });

const gameCount: number | string = cube.execute({
  operation: 'game.nonogram.line', version: 1,
  inputs: {line: {cells: ['unknown', 'filled'], clues: [1]}},
}).report.solution_count;
void gameCount;

// @ts-expect-error Legal replay requires an explicit move sequence.
cube.execute({operation: 'game.chess.apply', version: 1, inputs: {fen: '7k/8/8/8/8/8/8/K7 w - - 0 1'}});

const unicodeBytes: Uint8Array = cube.execute({
  operation: 'text.charset.transcode', version: 1,
  inputs: {input: Uint8Array.of(0xc3, 0xa9)},
  parameters: {from: 'utf8', to: 'iso8859_1'},
}).output;
const decimalTokens: string = cube.execute({
  operation: 'encoding.representation.bytes_to_text', version: 1,
  inputs: {input: unicodeBytes},
  parameters: {from: 'raw', to: 'decimal'},
}).output;
void decimalTokens;
