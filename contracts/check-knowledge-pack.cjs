const { readFileSync } = require('node:fs');
const { TextDecoder } = require('node:util');
const Ajv = require('ajv');
const validate = new Ajv().compile(require('./knowledge-pack.schema.json'));

function checkPack(bytes) {
  const json = new TextDecoder('utf-8', { fatal: true }).decode(bytes);
  let pack;
  try {
    pack = JSON.parse(json);
  } catch {
    // Native parser diagnostics can include excerpts from private input.
    throw new SyntaxError('Invalid JSON');
  }
  if (!validate(pack)) {
    const error = validate.errors[0];
    throw new Error(`${error.instancePath || error.dataPath || 'pack'} ${error.message}`);
  }

  const ids = new Set();
  for (const [index, entry] of pack.evidence.entries()) {
    if (ids.has(entry.id)) throw new Error(`Duplicate ID at evidence[${index}]`);
    ids.add(entry.id);
  }
}

module.exports = checkPack;

if (require.main === module) {
  try {
    if (process.argv.length !== 3) throw new Error('Usage: node check-knowledge-pack.cjs FILE');
    checkPack(readFileSync(process.argv[2]));
    console.log('Knowledge pack passed schema and ID checks.');
  } catch (error) {
    console.error(error.message);
    process.exitCode = 1;
  }
}
