import assert from 'node:assert/strict';
import {execFileSync} from 'node:child_process';
import {readFileSync} from 'node:fs';
import {env, pipeline} from '@huggingface/transformers';
import {key, metrics, rank, select, tune, verify} from './scoring.mjs';

execFileSync('shasum', ['-a', '256', '-c', 'checksums']);
const cards = JSON.parse(readFileSync('../../contracts/cards.json'));
assert.equal(cards.length, 52);
const usable = cards.filter(c => c.answer.trim());
assert.equal(new Set(cards.map(key)).size, 52);
function cases(split) {
  return readFileSync(split + '.tsv', 'utf8').trim().split('\n').map(line => {
    const [group, gold, query] = line.split('\t');
    assert(query && (gold === '-' || usable.some(c => key(c) === gold)));
    return {group, gold, query};
  });
}

env.allowRemoteModels = false;
env.localModelPath = '.local/';
const start = performance.now();
const encoder = await pipeline('feature-extraction', 'e5', {
  dtype: 'q8', device: 'cpu', session_options: {intraOpNumThreads: 2}
});
async function encode(input) {
  const {data} = await encoder(input, {pooling: 'mean', normalize: true});
  assert.equal(data.length, 384);
  assert(Math.abs(data.reduce((sum, x) => sum + x*x, 0) - 1) < 1e-4);
  return data;
}

const index = [];
for (const card of usable) {
  const vector = await encode('passage: ' + card.question + ' ' + card.answer);
  index.push({card, vector});
}
console.log('Load and index ms', Math.round(performance.now() - start));

async function run(rows) {
  const queries = ['warm up', ...rows.map(r => r.query)];
  const lines = execFileSync('./target/release/lexical', {input: JSON.stringify(queries)})
    .toString().trim().split('\n').slice(1);
  assert.equal(lines.length, rows.length);
  for (const [i, row] of rows.entries()) {
    const [ns, rust] = JSON.parse(lines[i]);
    const before = performance.now();
    const q = await encode('query: ' + row.query);
    const scores = index.map(({card, vector}) => ({
      card, score: vector.reduce((sum, v, j) => sum + v*q[j], 0)
    }));
    const shared = performance.now() - before;
    const t = performance.now();
    const vector = rank(scores);
    const u = performance.now();
    const hybrid = rank(scores, rust);
    const ms = {rust: ns / 1e6, vector: shared + (u - t),
      hybrid: shared + (performance.now() - u) + ns / 1e6};
    for (const hits of [rust, vector.map(h => h.card), hybrid.map(h => h.card)]) {
      verify(cards, hits);
    }
    Object.assign(row, {rust, vector, hybrid, ms});
  }
  return rows;
}

await run([{query: 'warm up'}]);
const dev = await run(cases('dev'));
const thresholds = {rust: null, vector: tune(dev, 'vector'), hybrid: tune(dev, 'hybrid')};
console.log('Thresholds', thresholds);
function report(split, rows) {
  for (const [method, threshold] of Object.entries(thresholds)) {
    const times = rows.map(r => r.ms[method]).sort((a,b) => a-b);
    const pct = p => +times[Math.ceil(p * times.length)-1].toFixed(3);
    const groups = {};
    for (const group of new Set(rows.map(r => r.group))) {
      groups[group] = metrics(rows.filter(r => r.group === group), method, threshold);
    }
    console.log(split, method, JSON.stringify({...metrics(rows, method, threshold),
      p50: pct(.5), p95: pct(.95), groups}));
  }
  for (const method of ['vector', 'hybrid']) {
    const raw = metrics(rows, method, -Infinity);
    const ru = metrics(rows.filter(r => r.group === 'ru'), method, -Infinity);
    console.log(split, method, 'before threshold', JSON.stringify({raw, ru}));
  }
  console.log('split\tgroup\tquery\tgold\trust\tvector\thybrid\tvectorMax\thybridMax\tvectorRaw\thybridRaw');
  for (const row of rows) {
    const results = Object.entries(thresholds).map(([m,t]) =>
      select(row,m,t).map(key).join(',') || '-');
    console.log([split, row.group, row.query, row.gold, ...results,
      row.vector[0].score.toFixed(5), row.hybrid[0].score.toFixed(5),
      ...['vector','hybrid'].map(m => select(row,m,-Infinity).map(key).join(','))].join('\t'));
  }
}

const query = process.argv.slice(2).join(' ').trim();
if (query) {
  const [row] = await run([{query}]);
  for (const [method, threshold] of Object.entries(thresholds)) {
    const accepted = select(row, method, threshold);
    console.log(method, 'accepted', JSON.stringify(accepted, null, 2));
    if (!accepted.length && method !== 'rust') {
      console.log(method, 'REFUSED. Diagnostic candidates only (below threshold):');
      for (const {score, card} of row[method]) {
        console.log(score.toFixed(5), key(card), card.question);
      }
    }
  }
} else {
  report('dev', dev);
  const test = cases('test');
  assert(test.every(r => !dev.some(d => d.query === r.query ||
    (r.gold !== '-' && d.gold === r.gold))));
  report('test', await run(test));
}
await encoder.dispose();
