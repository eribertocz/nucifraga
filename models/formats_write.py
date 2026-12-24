"""Writes a small storage with only what architecture/formats.md says. `formats_read.js` must open it.
Needs the package `cryptography`. Run: python formats_write.py <directory>"""
import os, sys, json, hashlib, hmac, base64
from cryptography.hazmat.primitives.ciphers.aead import AESGCM
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey
from cryptography.hazmat.primitives import serialization as z
root = sys.argv[1]; b64 = lambda b: base64.urlsafe_b64encode(b).rstrip(b'=').decode()
canon = lambda d: json.dumps(d, sort_keys=True, separators=(',', ':'), ensure_ascii=False).encode()   # RFC 8785 for these documents
def digest(d):                                                                                         # FMT-2.1
    d = {k: v for k, v in d.items() if k != 'signatures'}
    return hashlib.sha256(d['contract'].encode() + b'\0' + d['contract_version'].split('.')[0].encode() + b'\0' + canon(d))
def put(path, data):
    f = os.path.join(root, path); os.makedirs(os.path.dirname(f), exist_ok=True); open(f, 'xb').write(data)
def seal(key, plain, *parts):                                                                          # FMT-5.1, 5.2
    n = os.urandom(12); return n + AESGCM(key).encrypt(n, plain, '\0'.join(parts).encode())
BORN = '2026-12-23T10:00:00.000Z'
summed = lambda b: hashlib.sha256(b).hexdigest().encode() + b'\n' + b                                  # FMT-3.9
def new_key(path, wrapping, by='storage'):
    k = os.urandom(32); put('keys/' + path, summed(f'{by} {BORN}\n'.encode() + seal(wrapping, k, 'key', 'keys/' + path, BORN))); return k
master = os.urandom(32); sign = Ed25519PrivateKey.generate()
os.makedirs(root); put('format', b'nucifraga 1\n')
put('../outside.storage.key', master.hex().encode() + b'\n')
put('../outside.audit.pub', b64(sign.public_key().public_bytes(z.Encoding.Raw, z.PublicFormat.Raw)).encode())
names = new_key('_/names', master)
p = hmac.new(names, b'https://id.example.com\0ana', hashlib.sha256).hexdigest()[:32]                   # FMT-3.1
person = new_key(f'{p}/person-1', master); talk = new_key(f'{p}/c1', person, f'keys/{p}/person-1')
def stream(kind, id, bodies, secret=None):
    prev = digest(dict(contract='nucifraga.stream_start', contract_version='1.0.0', kind=kind, id=id)).hexdigest(); batch = []
    for n, body in enumerate(bodies, 1):
        if secret: body = {'key': secret[0], 'data': b64(seal(secret[1], canon(body), 'event', kind, id, str(n)))}
        e = dict(contract='nucifraga.stored_event', contract_version='1.0.0', n=n, kind=kind, schema_version=1, at='2026-12-23T10:00:00.000Z', replica='r1', body=body, previous=prev)
        prev = digest(e).hexdigest(); batch.append(e)
    put(f'streams/{kind}/{id}/{1:012d}', summed(canon(batch))); return dict(kind=kind, id=id, n=len(bodies), hash=prev)
doc = lambda name, **m: dict(contract='nucifraga.' + name, contract_version='1.0.0', **m)
authority = stream('authority', '_', [{'accepted': p}]); mandate = stream('mandate', 'd1', [{'state': 'active'}, {'state': 'ended'}])
stream('conversation', 'c1', [{'text': '¿Por qué bajó el norte?'}, {'text': 'Por falta de stock'}], (f'keys/{p}/c1', talk))
def blob(data): b = b'\n' + data; h = hashlib.sha256(b).hexdigest(); put(f'blobs/seals/_/{h}', b); return h    # FMT-3.4
part = doc('heads', heads=[mandate]); place = hashlib.sha256(b'mandate\0d1').hexdigest()[:2]                  # FMT-4.3
index = doc('heads_index', parts={place: dict(hash=digest(part).hexdigest(), blob=blob(canon(part)))})
s = doc('seal', installation='i1', number=1, at='2026-12-23T10:01:00.000Z', seal_before=None, passkey_existed=True, authority=authority, removals=[], heads=digest(index).hexdigest(), heads_blob=blob(canon(index)))
s['signatures'] = [dict(kid='k1', alg='EdDSA', value=b64(sign.sign(digest(s).digest())))]              # FMT-2.6
stream('seals', '_', [s]); print('written')
