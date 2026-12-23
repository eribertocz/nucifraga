// Opens what formats_write.py wrote, with only architecture/formats.md. Shares no code with it.
// Run: node formats_read.js <directory>
const fs = require('fs'), c = require('crypto'), path = require('path'); const root = process.argv[2];
const read = p => fs.readFileSync(path.join(root, p)), un = s => Buffer.from(s, 'base64url');
const canon = v => Array.isArray(v) ? '[' + v.map(canon).join(',') + ']' : v && typeof v === 'object'
  ? '{' + Object.keys(v).sort().map(k => JSON.stringify(k) + ':' + canon(v[k])).join(',') + '}' : JSON.stringify(v);
const hash = d => { const { signatures, ...r } = d; return c.createHash('sha256').update(d.contract + '\0' + d.contract_version.split('.')[0] + '\0' + canon(r)).digest(); };
const open = (key, b, ...aad) => { const d = c.createDecipheriv('aes-256-gcm', key, b.subarray(0, 12)); d.setAAD(Buffer.from(aad.join('\0')));
  d.setAuthTag(b.subarray(-16)); return Buffer.concat([d.update(b.subarray(12, -16)), d.final()]); };
const key = (p, by, name = 'storage') => { const b = read(p), i = b.indexOf(10); if (b.subarray(0, i).toString() !== name) throw Error('wrapped by another key'); return open(by, b.subarray(i + 1), 'key', p); };
const master = Buffer.from(read('../outside.storage.key').toString().trim(), 'hex'), names = key('keys/_/names', master);
const p = c.createHmac('sha256', names).update('https://id.example.com\0ana').digest('hex').slice(0, 32);
const follow = (kind, id) => { let prev = hash({ contract: 'nucifraga.stream_start', contract_version: '1.0.0', kind, id }).toString('hex');
  const es = JSON.parse(read(`streams/${kind}/${id}/000000000001`)); es.forEach((e, i) => { if (e.previous !== prev || e.n !== i + 1) throw Error('chain broken'); prev = hash(e).toString('hex'); }); return { es, prev }; };
const person = key(`keys/${p}/person-1`, master), talk = follow('conversation', 'c1').es
  .map(e => JSON.parse(open(key(e.body.key, person, `keys/${p}/person-1`), un(e.body.data), 'event', 'conversation', 'c1', String(e.n))).text);
const seal = follow('seals', '_').es[0].body;
const list = JSON.parse(read(`blobs/${seal.heads_blob.slice(0, 2)}/${seal.heads_blob}`).subarray(1)); if (seal.seal_before !== null || !seal.at) throw Error('first seal');
if (hash(list).toString('hex') !== seal.heads) throw Error('other list');
const pub = c.createPublicKey({ key: { kty: 'OKP', crv: 'Ed25519', x: read('../outside.audit.pub').toString() }, format: 'jwk' });
const signed = c.verify(null, hash(seal), pub, un(seal.signatures[0].value));
const heads = () => [seal.authority, ...list.heads].every(h => { try { const f = follow(h.kind, h.id); return f.prev === h.hash && f.es.length === h.n; } catch { return false; } });
console.log('conversation:', talk.join(' / '), '| seal signed:', signed, '| streams as sealed:', heads());
const f = path.join(root, 'streams/mandate/d1/000000000001'), whole = fs.readFileSync(f);
fs.writeFileSync(f, canon(JSON.parse(whole).slice(0, 1))); console.log('the end of the mandate is deleted; streams as sealed:', heads()); fs.writeFileSync(f, whole);
