// Proof of APR-4.14: a signing key derived in the browser from the 128 bits of the recovery code.
// The service keeps only the public part. Run: node recovery_key.js
const { chromium } = require('playwright'); const http = require('http'); const { webcrypto: w } = require('crypto');
const page = code => (async code => {
  const s = crypto.subtle, hex = h => Uint8Array.from(h.match(/../g).map(x => parseInt(x, 16)));
  const pre = hex('302e020100300506032b657004220420');            // PKCS#8 of an Ed25519 seed
  const derive = async raw => { const k = await s.importKey('raw', raw, 'HKDF', false, ['deriveBits']);
    const seed = new Uint8Array(await s.deriveBits({ name: 'HKDF', hash: 'SHA-256', salt: new Uint8Array(32), info: new TextEncoder().encode('nucifraga recovery 1') }, k, 256));
    const b = new Uint8Array(48); b.set(pre); b.set(seed, 16);
    const x = await s.importKey('pkcs8', b, 'Ed25519', true, ['sign']); const j = await s.exportKey('jwk', x);
    return [await s.importKey('pkcs8', b, 'Ed25519', false, ['sign']), j.x]; };
  const raw = code ? hex(code) : crypto.getRandomValues(new Uint8Array(16));
  const [k, pub] = await derive(raw); const msg = new TextEncoder().encode('new passkey of this person');
  const sig = new Uint8Array(await s.sign('Ed25519', k, msg));
  return { code: [...raw].map(x => x.toString(16).padStart(2, '0')).join(''), pub, sig: [...sig] };
})(code);
(async () => {
  const srv = http.createServer((q, r) => { r.setHeader('content-type', 'text/html'); r.end('<!doctype html>'); }).listen(0);
  const b = await chromium.launch(); const url = 'http://localhost:' + srv.address().port;
  const run = async c => { const x = await b.newContext(), p = await x.newPage(); await p.goto(url); const r = await p.evaluate(page, c); await x.close(); return r; };
  const a = await run(null), again = await run(a.code), other = await run('00'.repeat(16));
  const pub = await w.subtle.importKey('jwk', { kty: 'OKP', crv: 'Ed25519', x: a.pub }, 'Ed25519', false, ['verify']);
  const ok = s => w.subtle.verify('Ed25519', pub, Uint8Array.from(s), new TextEncoder().encode('new passkey of this person'));
  console.log(b.version(), '| same code in another browser gives the same key:', a.pub === again.pub, '| the service verifies it:', await ok(again.sig), '| another code is refused:', !(await ok(other.sig)));
  await b.close(); srv.close();
})();
