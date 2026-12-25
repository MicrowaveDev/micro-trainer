import test from 'node:test';
import assert from 'node:assert/strict';
import {metrics, rank, select, tune, verify} from './scoring.mjs';

const a = {documentKey: 'a', blockKey: '1', answer: 'Full text.', senior: 'More'};
const b = {...a, documentKey: 'b'};

test('rejects unknown documents, duplicate hits and incomplete answers', () => {
  verify([a], [{...a}]);
  for (const hits of [[b], [a,a], [{...a, answer:'Full'}], [{...a, senior:undefined}]]) {
    assert.throws(() => verify([a], hits));
  }
});

test('semantic hit survives missing lexical match and cutoff is per card', () => {
  const hybrid = rank([{card:a,score:.9}, {card:b,score:.8}], [b]);
  assert.deepEqual(select({hybrid}, 'hybrid', .9), [a]);
});

test('calibration separates negatives and counts wrong positive results as misses', () => {
  const vector = [{card:b, score:.85}, {card:a, score:.83}];
  const rows = [{gold:'b/1', vector}, {gold:'a/1', vector},
    {gold:'-', vector:[{card:b,score:.84}]}];
  assert.equal(tune(rows, 'vector'), .85);
  assert.deepEqual(metrics(rows, 'vector', .85), {
    positives:2, negatives:1, top1:1, top3:1, misses:1, empty:0, falseHits:0
  });
  assert.equal(metrics(rows, 'vector', .83).top3, 2);
  assert.equal(metrics(rows, 'vector', .83).falseHits, 1);
});
