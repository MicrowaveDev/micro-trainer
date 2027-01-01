const assert = require('node:assert/strict');
const { test } = require('node:test');
const { spawnSync } = require('node:child_process');
const { mkdtempSync, rmSync, writeFileSync } = require('node:fs');
const { join } = require('node:path');
const checkPack = require('./check-knowledge-pack.cjs');
const example = require('./knowledge-pack.example.json');

function check(edit) {
  const pack = structuredClone(example);
  edit(pack, pack.evidence[0]);
  checkPack(Buffer.from(JSON.stringify(pack)));
}

test('fictional example and minimal pack', () => {
  check(() => {});
  check(pack => { pack.evidence.shift(); });
});

test('reject malformed UTF-8 and JSON', () => {
  assert.throws(() => checkPack(Buffer.from([0x22, 0xff, 0x22])), TypeError);
  assert.throws(() => checkPack(Buffer.from('{')), SyntaxError);
});

test('CLI does not echo malformed input', () => {
  const dir = mkdtempSync(join(__dirname, 'pack-test-'));
  try {
    const file = join(dir, 'invalid.json');
    writeFileSync(file, 'SYNTHETIC_PRIVATE_STRING');
    const result = spawnSync(process.execPath, [require.resolve('./check-knowledge-pack.cjs'), file],
      { encoding: 'utf8' });
    assert.equal(result.status, 1);
    assert.equal(result.stdout, '');
    assert.equal(result.stderr.trim(), 'Invalid JSON');
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test('require version 1 and closed objects', () => {
  for (const version of [2, '1', null]) {
    assert.throws(() => check(pack => { pack.version = version; }));
  }
  assert.throws(() => check(pack => { pack.permissions = []; }));
  assert.throws(() => check((_, entry) => { entry.path = 'file'; }));
});

test('require all fields except tags', () => {
  for (const key of ['version', 'name', 'evidence']) {
    assert.throws(() => check(pack => { delete pack[key]; }));
  }
  for (const key of ['id', 'title', 'text']) {
    assert.throws(() => check((_, entry) => { delete entry[key]; }));
  }
});

for (const [key, limit] of Object.entries({ name: 120, id: 64, title: 200, text: 4000, tag: 64 })) {
  test(`${key} must be nonblank and at most ${limit} code points`, () => {
    function set(value) {
      check((pack, entry) => {
        if (key === 'name') pack.name = value;
        else if (key === 'tag') entry.tags = [value];
        else entry[key] = value;
      });
    }
    set('📚'.repeat(limit));
    for (const value of ['', ' \t\n', 1, 'a'.repeat(limit + 1)]) {
      assert.throws(() => set(value));
    }
  });
}

test('bound evidence and tag arrays', () => {
  const entries = count => check((pack, entry) => {
    pack.evidence = Array.from({ length: count }, (_, i) => ({ ...entry, id: String(i) }));
  });
  const tags = count => check((_, entry) => { entry.tags = Array.from({ length: count }, (_, i) => String(i)); });
  entries(500);
  assert.throws(() => entries(501));
  assert.throws(() => entries(0));
  tags(16);
  assert.throws(() => tags(17));
  assert.throws(() => check((_, entry) => { entry.tags = 'trial'; }));
});

test('reject duplicate IDs even with different text', () => {
  assert.throws(() => check((pack, entry) => { pack.evidence[1].id = entry.id; }), /Duplicate ID/);
  assert.throws(() => check((pack, entry) => { pack.evidence.push(entry); }), /Duplicate ID/);
});
