// One-off generation of constant 4x4 solver tables for csTimer module 0.1.5.
// Only the move and pruning data is serialized. No puzzle state or seed is stored.
const fs = require('node:fs')
const { createHash } = require('node:crypto')
const { deflateRawSync } = require('node:zlib')
const assert = require('node:assert/strict')
const source = fs.readFileSync('vendor/cstimer_module.js', 'utf8')
assert.equal(createHash('sha256').update(source).digest('hex'),
  '07036d5af7ed4f418cde498f3e3157d21686c8ad7603c441341d58f9db543daa')
const names = 'Qa Xa Za ub gb eb cb jb rb fb Bb kb vb wb hb pb Qb Rb dc Pb cc Xb'.split(' ')
const init = 'function Oa(){Oa=r;$.now();bb();X();F();k();Z();x();fa();'
const end = 'Ab=new da}function Sa'
function load(js) {
  const mod = {exports:{}}
  new Function('module', 'require', js)(mod,require)
  return mod.exports
}
const original = load(source.replace(end, 'globalThis.tables={'+names.join(',')+'};'+end))
original.setSeed('duck timer cache validation')
const expected = Array.from({length:6}, (_, i) =>
  original.getScramble(i%2 ? '444bld':'444wca', 40))
const blocks = []
let loader = `{
  const data = globalThis.duckTables;
  let offset = 0;
  function take(n) {
    offset += n;
    return data.subarray(offset - n, offset);
  }
  function rows(n, width) {
    return Array.from({length:n}, () => take(width));
  }
  for (let i=0; i<sb.length; i++) bc[sb[i]] = i;
`
for (const name of names) {
  const v=global.tables[name]
  const matrix=Array.isArray(v[0])
  const values=matrix ? v.flat() : v
  assert.equal(values.length,v.length*(matrix ? v[0].length : 1))
  assert.ok(values.every(x=>Number.isInteger(x) && (x|0)===x))
  blocks.push(Buffer.from(Int32Array.from(values).buffer))
  loader += '  '+name+'='+(matrix ? 'rows('+v.length+', '+v[0].length+')' : 'take('+v.length+')')+';\n'
}
loader += `  if (offset !== data.length) throw Error('Invalid 4x4 data');
  delete globalThis.duckTables;
}
`
const bytes=Buffer.concat(blocks)
globalThis.duckTables = new Int32Array(bytes.buffer,bytes.byteOffset,bytes.length/4)
const fast=load(source.slice(0,source.indexOf(init)+init.length)+loader+source.slice(source.indexOf(end)))
fast.setSeed('duck timer cache validation')
for (const [i,moves] of expected.entries()) assert.equal(fast.getScramble(i%2?'444bld':'444wca',40),moves)
fs.writeFileSync('vendor/load-tables.js', loader)
fs.writeFileSync('vendor/444.deflate', deflateRawSync(bytes, {level:9}))
console.log('Verified normal and blindfolded 4×4 output against the original generator.')
