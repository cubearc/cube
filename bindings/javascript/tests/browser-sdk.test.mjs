import assert from 'node:assert/strict';
import { createServer } from 'node:http';
import { createRequire } from 'node:module';
import { readFile } from 'node:fs/promises';
import test from 'node:test';
import { recording } from './support/sstv.mjs';

const require = createRequire(import.meta.url);
const catalog = JSON.parse(await readFile(new URL('../../../contracts/v1/catalog.json', import.meta.url), 'utf8'));
const expectedAdapters = catalog.operations.filter(row => row.pipeline_adapter !== null).map(row => row.operation).sort();
const browserType = require(process.env.PLAYWRIGHT_MODULE ?? 'playwright')[process.env.BROWSER_ENGINE ?? 'chromium'];
const modules = ['browser.mjs', 'errors.mjs', 'transport.mjs', 'canonical-input.mjs', 'loading.mjs', 'build-info.mjs','runtime-metadata.mjs', 'worker.mjs', 'worker-client.mjs', 'wasm/cube_wasm.js', 'wasm/cube_wasm_bg.wasm'];

test('browser SDK verifies static assets and dedicated workers terminate and restart honestly', { timeout: 60000 }, async t => {
  let exampleMissing = true;
  const server = createServer(async (request, response) => {
    response.setHeader('Cross-Origin-Opener-Policy', 'same-origin');
    response.setHeader('Cross-Origin-Embedder-Policy', 'require-corp');
    const path = new URL(request.url, 'http://localhost').pathname;
    if (path === '/docs/playground/') {
      response.writeHead(200, { 'Content-Type': 'text/html' }).end('<!doctype html><meta charset="utf-8"><title>SDK integration</title>');
      return;
    }
    if (path === '/docs/playground/martin.pcm') {
      response.writeHead(200, { 'Content-Type': 'application/octet-stream' })
        .end(recording('martin_m1', 44, 31, 48000));
      return;
    }
    if (path === '/docs/sdk-example/examples/static/') {
      response.writeHead(200, { 'Content-Type': 'text/html' }).end(await readFile(new URL('../examples/static/index.html', import.meta.url)));
      return;
    }
    if (path === '/docs/sdk-example/dist/wasm/cube_wasm_bg.wasm' && exampleMissing) { exampleMissing = false; response.writeHead(404).end(); return; }
    const module = path.replace('/docs/playground/sdk/', '').replace('/docs/sdk-example/dist/', '');
    if (!modules.includes(module)) { response.writeHead(404).end(); return; }
    try {
      const bytes = await readFile(new URL(`../dist/${module}`, import.meta.url));
      // Intentionally use a non-streaming Wasm MIME type to test byte loading.
      response.writeHead(200, { 'Content-Type': module.endsWith('.wasm') ? 'application/octet-stream' : 'text/javascript' })
        .end(bytes);
    } catch { response.writeHead(404).end(); }
  });
  server.listen(0, '127.0.0.1');
  await new Promise((resolve, reject) => { server.once('listening', resolve); server.once('error', reject); });
  t.after(() => { server.closeAllConnections(); server.close(); });
  const browser = await browserType.launch({ headless: true, ...(process.env.BROWSER_EXECUTABLE ? { executablePath: process.env.BROWSER_EXECUTABLE } : {}) });
  t.after(() => browser.close());
  const page = await browser.newPage();
  const origin = `http://127.0.0.1:${server.address().port}`;
  const external = [];
  page.on('request', request => { if (!request.url().startsWith(origin)) external.push(request.url()); });
  await page.goto(`${origin}/docs/playground/`);
  const result = await page.evaluate(async () => {
    const { createCube } = await import('./sdk/browser.mjs');
    let missing;
    try { await createCube({ wasm: new URL('./missing.wasm', location.href) }); }
    catch (error) { missing = error.code; }
    const cube = await createCube();
    const direct = cube.execute({ operation: 'encoding.base64.decode', version: 1, inputs: { input: 'AP8=' } });
    const { createWorkerCube } = await import('./sdk/worker-client.mjs');
    const worker = await createWorkerCube();
    const original = typeof SharedArrayBuffer === 'function' ? new Uint8Array(new SharedArrayBuffer(4)) : new Uint8Array(4);
    original.set([0, 255, 128, 1]);
    const invocation = worker.execute({ operation: 'encoding.base64.encode', version: 1, inputs: { input: original } }, { context: { revision: 7 } });
    original.fill(1);
    const encoded = await invocation;
    const controller = new AbortController();
    const slow = worker.catalogJson({ signal: controller.signal }).then(() => 'completed', error => error.code);
    const busy = await worker.execute({ operation: 'encoding.base64.decode', version: 1, inputs: { input: '' } }).then(() => 'unexpected-success', error => error.code);
    controller.abort();
    const stopped = await slow;
    const decoded = await worker.execute({ operation: 'encoding.base64.decode', version: 1, inputs: { input: encoded.value.output } });
    const recording = new Uint8Array(await (await fetch('./martin.pcm')).arrayBuffer());
    const sstv = { operation: 'audio.signal.sstv', version: 1, inputs: { input: recording },
      parameters: { mode: 'martin_m1', sample_rate: 48000, start_sample: 31 } };
    const {value: frame} = await worker.execute(sstv);
    const largeContext = await worker.execute(sstv, {context: 'x'.repeat(1024 * 1024)})
      .then(() => 'unexpected-success', error => error.code);
    const largeOtherOperation = await worker.execute({
      operation: 'encoding.base64.encode', version: 1, inputs: { input: recording },
    }).then(() => 'unexpected-success', error => error.code);
    const mzBytes = new Uint8Array(3 << 20);
    mzBytes.set([0x4d, 0x5a, 36, 0, 1, 0, 0, 0, 2, 0]);
    const legacy = await worker.execute({
      operation: 'file.dos_layout.inspect', version: 1, inputs: {input: mzBytes},
      parameters: {profile: 'mz'},
    });
    const protocolRequest = {
      operation: 'encoding.mime_base64.encode', version: 1,
      inputs: { input: new Uint8Array(1 << 20) },
    };
    const protocol = await worker.execute(protocolRequest);
    const sameProtocolOutput = cube.execute(protocolRequest).output;
    const protocolSummary = {
      workerLength: protocol.value.output.length,
      directLength: sameProtocolOutput.length,
      leading: Array.from(protocol.value.output.subarray(74, 79)),
    };
    const game = await worker.execute({
      operation: 'game.chess.pgn.parse', version: 1,
      inputs: { input: ' '.repeat((1 << 20) - 1) + '*' },
    });
    const gameSummary = { span: game.value.report.games[0].span, result: game.value.report.games[0].result };
    const transcoded = (await worker.execute({
      operation: 'text.charset.transcode', version: 1,
      inputs: {input: new Uint8Array(1 << 19).fill(65)},
      parameters: {from: 'ascii', to: 'utf32_le'},
    })).value.output;
    const conversionSummary = {length: transcoded.length, last: Array.from(transcoded.subarray(-4))};
    worker.terminate();
    return { frame, protocolSummary, gameSummary, conversionSummary, legacy: legacy.value.report, largeContext, largeOtherOperation, missing, direct: Array.from(direct.output), encoded, stopped, busy,
      decoded: Array.from(decoded.value.output), firstGeneration: encoded.generation, nextGeneration: decoded.generation,
      original: Array.from(original), adapterIds: worker.pipelineAdapters.map(row => row.operation).sort(), sourceDirty: worker.build.sourceDirty };
  });
  assert.equal(result.missing, 'initialization_failed');
  assert.deepEqual(result.direct, [0, 255]);
  assert.equal(result.encoded.value.output, 'AP+AAQ==');
  assert.deepEqual(result.encoded.context, { revision: 7 });
  assert.equal(result.stopped, 'worker_terminated');
  assert.equal(result.busy, 'resource_limit');
  assert.ok(result.nextGeneration > result.firstGeneration);
  assert.deepEqual(result.decoded, [0, 255, 128, 1]);
  assert.deepEqual(result.original, [1, 1, 1, 1]);
  assert.deepEqual(result.adapterIds, expectedAdapters);
  const base64Length = Math.ceil((1 << 20) / 3) * 4;
  const wireLength = base64Length + 2 * (Math.ceil(base64Length / 76) - 1);
  assert.deepEqual(result.protocolSummary, {
    workerLength: wireLength, directLength: wireLength, leading: [65, 65, 13, 10, 65],
  });
  assert.deepEqual(result.gameSummary, { span: { start: (1 << 20) - 1, end: 1 << 20 }, result: '*' });
  assert.deepEqual(result.conversionSummary, {length: 2 << 20, last: [65, 0, 0, 0]});
  assert.equal(result.legacy.kind, 'mz');
  assert.deepEqual(result.legacy.load_image, {offset: 32, length: 4});
  assert.equal(result.legacy.trailing_length, (3 << 20) - 36);
  assert.equal(result.frame.output.status, 'decoded');
  assert.equal(result.frame.output.vis, 44);
  assert.equal(result.frame.image.width, 320);
  assert.equal(result.frame.image.height, 256);
  const pixels = Buffer.from(result.frame.image.samples.base64, 'base64');
  const half = 320 * 128 * 3;
  assert.deepEqual(pixels.subarray(0, half), Buffer.alloc(half, Buffer.from([192, 64, 128])));
  assert.deepEqual(pixels.subarray(half), Buffer.alloc(half, Buffer.from([96, 224, 24])));
  assert.equal(result.largeContext, 'resource_limit');
  assert.equal(result.largeOtherOperation, 'resource_limit');
  await page.goto(`${origin}/docs/sdk-example/examples/static/`);
  await page.waitForFunction(() => document.querySelector('#status').textContent.includes('Run again to retry.'));
  await page.locator('#run').click();
  await page.getByText('2 exact bytes ready.', { exact: true }).waitFor();
  const [download] = await Promise.all([page.waitForEvent('download'), page.locator('#download').click()]);
  assert.deepEqual(new Uint8Array(await readFile(await download.path())), Uint8Array.of(0, 255));
  await page.locator('#stop').click();
  await page.getByText('Worker ended. Another run will initialize a fresh worker.', { exact: true }).waitFor();
  await page.locator('#run').click();
  await page.getByText('2 exact bytes ready.', { exact: true }).waitFor();
  assert.deepEqual(external, []);
  t.diagnostic(`Actual browser ${browser.version()}; Wasm integrity, non-root loading, worker ownership, termination and restart verified`);
});
