import assert from 'node:assert/strict';

export const key = card => card.documentKey + '/' + card.blockKey;

export function verify(cards, hits) {
  assert(hits.length <= 3);
  assert.equal(new Set(hits.map(key)).size, hits.length);
  for (const hit of hits) {
    assert(hit.answer.trim());
    assert.deepEqual(hit, cards.find(card => key(card) === key(hit)));
  }
}

export function rank(scores, lexical = []) {
  const bonus = new Map(lexical.map((card, i) => [key(card), 0.015 / (i + 1)]));
  return scores.map(({card, score}) => ({card, score: score + (bonus.get(key(card)) ?? 0)}))
    .sort((a, b) => b.score - a.score).slice(0, 3);
}

export function select(row, method, threshold) {
  if (method === 'rust') return row.rust;
  return row[method].filter(hit => hit.score >= threshold).map(hit => hit.card);
}

export function metrics(rows, method, threshold) {
  let positives = 0, top1 = 0, top3 = 0, falseHits = 0, empty = 0;
  for (const row of rows) {
    const keys = select(row, method, threshold).map(key);
    if (row.gold === '-') {
      if (keys.length) falseHits++;
    } else {
      positives++;
      if (keys[0] === row.gold) top1++;
      if (keys.includes(row.gold)) top3++;
      if (!keys.length) empty++;
    }
  }
  return { positives, negatives: rows.length - positives, top1, top3,
    misses: positives - top3, empty, falseHits };
}

export function tune(dev, method) {
  let best = -Infinity, threshold;
  for (let i = 700; i <= 1020; i++) {
    const {top1, positives, falseHits, negatives} = metrics(dev, method, i / 1000);
    const utility = top1 * negatives - falseHits * positives;
    if (utility >= best) {
      best = utility;
      threshold = i / 1000;
    }
  }
  return threshold;
}
