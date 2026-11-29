import { createCube } from '@cubearc/cube';

const cube = await createCube();
const converted = cube.execute({
  operation: 'encoding.representation.text_to_text', version: 1,
  inputs: {input: 'AP8='}, parameters: {from: 'base64', to: 'hex'},
});
const hexadecimal: string = converted.output;
if (hexadecimal !== '00ff') throw new Error('Expected two exact bytes');

const {output} = cube.execute({
  operation: 'text.charset.transcode', version: 1,
  inputs: {input: Uint8Array.of(0xc3, 0xa9)},
  parameters: {from: 'utf8', to: 'iso8859_1'},
});
const latin1: Uint8Array = output;
if (latin1.length !== 1 || latin1[0] !== 0xe9) throw new Error('Expected Latin-1 é');
