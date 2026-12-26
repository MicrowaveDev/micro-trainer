// Run from the temporary export created by run.sh.
import { readFileSync as file, existsSync, writeFileSync } from 'node:fs';
import { randomBytes, createHash } from 'node:crypto';
import { spawn } from 'node:child_process';
import { once } from 'node:events';
import http from 'node:http';
import https from 'node:https';
import assert from 'node:assert/strict';
import { buildApp } from './src/app.ts';
import { loadEnv } from './src/config/env.ts';

const [, , fixtures, binary, speechDir, model, desktop] = process.argv;
const prepared = process.env.MT_SEARCH_REPLAY === "prepared";
const filtered = prepared || process.env.MT_SEARCH_REPLAY === "filtered";
const cards = JSON.parse(file(fixtures + '/cards.json'));
const cases = JSON.parse(file(fixtures + '/cases.json'));
let expectedQueries = cases.reduce((n, c) => n + c.queries, 0);
if (existsSync('replay.jsonl')) {
  const turns = file('replay.jsonl', 'utf8').trim().split(/\r?\n/).map(line => JSON.parse(line));
  // These are isolated six-second slots. Reject ambiguous split/duplicate
  // events instead of inflating hits. Missing turns remain in the denominator.
  const replay = cases.map((c, i) => {
    const matches = turns.filter(t => Math.floor(t.startMs / 6000) === i);
    assert.ok(matches.length <= 1);
    const turn = matches[0];
    if (turn) assert.equal(turn.channel, c.channel);
    const queries = Number(turn?.query === true && turn.channel === 'Call');
    if (queries !== c.queries) console.log('trigger mismatch', c.turnId, queries);
    expectedQueries += queries;
    return {...c, text: turn?.text ?? '', queries};
  });
  writeFileSync('replay.json', JSON.stringify(replay));
}
const token = () => randomBytes(32).toString('hex');
const password = token();
const search = token();
const admin = token();

// A deterministic bag of word stems, deliberately not a semantic model.
async function embed(text) {
  const values = new Array(1536).fill(0);
  const words = text.toLowerCase().match(/[a-z0-9]{3,}/g) ?? [];
  for (const word of words) {
    if (/^(the|what|how|you|does|would|for|and|with|are|did)$/.test(word)) continue;
    const hash = createHash('sha256').update(word.slice(0, 4)).digest();
    values[hash.readUInt32LE() % values.length]++;
  }
  if (!values.some(Boolean)) values[0] = 1;
  return values;
}

let app;
let pageCount = 0;
let queryCount = 0;
async function proxy(req, res) {
  const parts = [];
  for await (const part of req) parts.push(part);
  const body = Buffer.concat(parts).toString();
  if (req.url === '/v1/materials/search') {
    assert.equal(req.headers.cookie, undefined);
    const payload = JSON.parse(body);
    assert.equal(typeof payload.query, 'string');
    const expected = filtered
      ? {query: payload.query, type: 'questions_answers', answeredOnly: true}
      : {query: payload.query};
    // Only the second probe selects a company. Neither previous revision accepts tags.
    if (prepared && queryCount === 1) expected.preferredTags = ['company:fern'];
    assert.deepEqual(payload, expected);
    queryCount++;
  } else {
    assert.equal(req.headers.authorization, undefined);
    if (req.url.startsWith('/api/library')) pageCount++;
  }
  const result = await app.inject({method: req.method, url: req.url, headers: req.headers, payload: body || undefined});
  res.writeHead(result.statusCode, result.headers);
  res.end(result.body);
}

async function start(tls) {
  const server = tls
    ? https.createServer({key: file('leaf.key'), cert: file('leaf.pem')}, proxy)
    : http.createServer(proxy);
  server.listen(0, '127.0.0.1');
  await once(server, 'listening');
  const origin = (tls ? 'https' : 'http') + '://127.0.0.1:' + server.address().port;
  Object.assign(process.env, {
    DATABASE_URL: 'postgresql://trainer@127.0.0.1/postgres?host=' + encodeURIComponent(process.cwd()),
    NODE_ENV: 'test', LOG_LEVEL: 'error', MATERIALS_MODE: 'true',
    MATERIALS_ORIGIN: origin, MATERIALS_SESSION_SECRET: token(),
    MATERIALS_VIEWER_PASSWORD: password, MATERIALS_MANAGEMENT_TOKEN: admin,
    MATERIALS_SEARCH_TOKEN: search, MATERIALS_MIN_SIMILARITY: '0.12',
    EMBEDDING_MODEL: 'offline-hashed-words-v1'
  });
  app = await buildApp(loadEnv(), {embeddingProvider: {embed, embedBatch: texts => Promise.all(texts.map(embed))}});
  await app.ready();
  // Check that Prisma is connected to this very cluster before any writes.
  const [row] = await app.prisma.$queryRawUnsafe('SHOW data_directory');
  assert.equal(row.data_directory, process.cwd() + '/pg');
  return {server, origin};
}

// Independent server probe after the client run, using only local hashed embeddings.
async function checkPreLimitFilter() {
  const query = 'quorvex nimbrella zuxolite';
  const block = (key, body) => ({key, title: query, body, keywords: []});
  for (const [type, blocks] of [
    ['project', [block('one', query), block('two', query)]],
    ['questions_answers', [block('pending', query), block('ready', 'Rotate the lens before use.')]],
  ]) {
    const key = 'probe-' + type;
    const document = {key, title: query, type, blocks};
    const response = await app.inject({method:'PUT', url:'/api/materials/' + key,
      headers: {authorization: 'Bearer ' + admin}, payload: {document, expectedRevision: 0}});
    assert.equal(response.statusCode, 200);
  }
  async function keys(payload) {
    const response = await app.inject({method:'POST', url:'/v1/materials/search',
      headers: {authorization: 'Bearer ' + search}, payload});
    assert.equal(response.statusCode, 200);
    return response.json().snippets.map(hit => hit.blockKey);
  }
  assert.deepEqual((await keys({query})).sort(), ['one', 'pending', 'two']);
  // Other corpus entries can collide in the hashed embedding bins.
  const hits = await keys({query, type: 'questions_answers', answeredOnly: true});
  assert.equal(hits[0], 'ready');
  assert.ok(!hits.some(key => ['one', 'pending', 'two'].includes(key)));
  console.log('Filtered search recovered fourth block');
}

async function compare(tls) {
  pageCount = queryCount = 0;
  const {server, origin} = await start(tls);
  try {
    if (tls) {
      for (const [key, items] of Object.entries(Object.groupBy(cards, card => card.documentKey))) {
        const document = {key, title: key, type: 'questions_answers',
          blocks: items.map(c => ({key: c.blockKey, title: c.question, body: c.answer || c.question, keywords: c.tags,
            ...(prepared && {senior: c.senior, example: c.example})}))};
        const response = await app.inject({method:'PUT', url:'/api/materials/' + key,
          headers: {authorization: 'Bearer ' + admin}, payload: {document, expectedRevision: 0}});
        assert.equal(response.statusCode, 200);
        if (prepared) {
          const repeat = await app.inject({method:'PUT', url:'/api/materials/' + key,
            headers: {authorization: 'Bearer ' + admin}, payload: {document, expectedRevision: 1}});
          assert.equal(repeat.json().changed, false);
        }
      }
    }
    const env = {MT_SEARCH_REPLAY: process.env.MT_SEARCH_REPLAY, MT_MEMORA_ANSWERED_ORIGIN: filtered ? origin : 'https://other.invalid'};
    const child = spawn(binary, [origin, fixtures], {stdio: ['pipe', 'inherit', 'inherit'], env});
    child.stdin.end(JSON.stringify({password, search}));
    const [exit] = await once(child, 'close');
    assert.equal(exit, 0);
    if (tls) {
      assert.equal(pageCount, Math.ceil(cards.length / 50));
      assert.equal(queryCount, expectedQueries + 3);
      if (speechDir) {
        const probe = spawn('/usr/bin/time', ['-l', desktop, '--synthetic-replay', speechDir, model, origin],
          {stdio: ['pipe', 'inherit', 'inherit'], env: {...process.env, ...env}});
        probe.stdin.end(JSON.stringify({password, search}));
        const [code] = await once(probe, 'close');
        assert.equal(code, 0);
        console.log('Desktop search requests', queryCount - expectedQueries - 3);
      }
      if (filtered) await checkPreLimitFilter();
    }
  } finally {
    server.close();
    await app.close();
  }
}
await compare(false);
await compare(true);
