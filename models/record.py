"""FMT-4 and AUD-2 whole: chains, seals, heads, key changes, restores, expiry and the outside copy, with real hashes and
signatures, and a verifier that follows FMT-4.11. Every honest history has to verify, and every attack has to be found.
`python3 models/record.py --examples` writes again the valid examples of the contracts, with invented data, and
`models/record-cases.json`: each case as the files of its storage and of its outside place, with what has to be found."""
import copy, hashlib, json, sys, base64
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey as Private, Ed25519PublicKey as Public
from cryptography.hazmat.primitives.serialization import Encoding, PublicFormat
INSTALLATION = '3f0c8a52-7d1e-4b6a-9c35-0e2f4a6b8c1d'
b64 = lambda b: base64.urlsafe_b64encode(b).rstrip(b'=').decode()
raw = lambda s: base64.urlsafe_b64decode(s + '=' * (-len(s) % 4))
canon = lambda d: json.dumps(d, sort_keys=True, separators=(',', ':'), ensure_ascii=False).encode()
sha = lambda b: hashlib.sha256(b).hexdigest()
def of(name, d): return sha(name.encode() + b'\0' + b'1' + b'\0' + canon({k: v for k, v in d.items() if k != 'signatures'}))
H = lambda d: of(d['contract'], d)                                        # FMT-2.1
doc = lambda name, **f: {'contract': 'nucifraga.' + name, 'contract_version': '1.0.0', **f}
def key(n): return Private.from_private_bytes(bytes([n]) * 32)
def x(k): return b64(k.public_key().public_bytes(Encoding.Raw, PublicFormat.Raw))
def thumb(p): return b64(hashlib.sha256(json.dumps({'crv': 'Ed25519', 'kty': 'OKP', 'x': p}, separators=(',', ':')).encode()).digest())
kid = lambda k: thumb(x(k))
def sign(d, *keys): return {**d, 'signatures': [{'kid': kid(k), 'alg': 'Ed25519', 'value': b64(k.sign(bytes.fromhex(H(d))))} for k in keys]}
def good(d, p):
    for s in d['signatures']:
        if s['kid'] == thumb(p):
            try: Public.from_public_bytes(raw(p)).verify(raw(s['value']), bytes.fromhex(H(d))); return True
            except Exception: return False
    return False
part = lambda l: sha(l['kind'].encode() + b'\0' + l['id'].encode())[:2]
def heads(lines):                                                         # FMT-4.3: the index, and the blobs by name
    parts = {}; blobs = {}
    for l in sorted(lines, key=lambda l: (l['kind'], l['id'])): parts.setdefault(part(l), []).append(l)
    rows = []
    for p in sorted(parts):
        h = doc('heads', part=p, lines=parts[p]); b = b'\n' + canon(h); blobs[sha(b)] = h; rows.append({'part': p, 'hash': H(h), 'blob': sha(b)})
    i = doc('heads_index', parts=rows); b = b'\n' + canon(i); blobs[sha(b)] = i
    return H(i), sha(b), blobs

class Nucifraga:
    """An installation: `chains` and `seals` are the storage, `out` the outside place by number and replica."""
    def __init__(s, k): s.key = k; s.old = None; s.chains = {}; s.points = {}; s.seals = []; s.blobs = {}; s.out = {}; s.place = 'read'; s.minute = 0; s.live = None; s.waiting = []; s.lists = {}
    def at(s): s.minute += 1; return f'2027-01-{1 + s.minute // 1440:02}T{s.minute // 60 % 24:02}:{s.minute % 60:02}:00.000Z'
    def event(s, kind, n, body, previous, replica): return doc('stored_event', n=n, kind=kind, schema_version=1, at=s.at(), replica=replica, body=body, previous=previous)
    def start(s, replica):
        s.live = replica; b = doc('audit_start', installation=INSTALLATION, replica=replica, seal=H(s.seals[-1]['body']) if s.seals else None)
        s.chains[replica] = [s.event('audit', 1, b, H(b), replica)]; s.act('service.started', version='0.2.0', configuration=sha(b'invented'))
    def act(s, act, by='service', result='done', replica=None, code=None, **about):
        c = s.chains[replica or s.live]; b = doc('audit_record', act=act, by=by, authority='configuration' if by == 'service' else 'operator', result=result, code=code, about=about)
        c.append(s.event('audit', c[-1]['n'] + 1, b, H(c[-1]), replica or s.live)); return c[-1]
    def command(s, replica, act, **about):                                # AUD-1.6: a chain of its own
        b = doc('audit_start', installation=INSTALLATION, replica=replica, seal=H(s.seals[-1]['body']) if s.seals else None)
        s.chains[replica] = [s.event('audit', 1, b, H(b), replica)]; return s.act(act, 'command', replica=replica, **about)
    def line(s, r): c = s.chains[r]; return {'first': s.points[r]['n'] + 1 if r in s.points else 1, 'n': c[-1]['n'], 'hash': H(c[-1])}
    def lines(s): return [dict(kind='audit', id=r, **s.line(r)) for r in s.chains if r != s.live]
    def seal(s, left=(), restore=None):
        up = s.seals[-1]['body'] if s.seals else None; o = restore and restore['outside']; keys = [s.key]; old = None; number = max(up['number'] if up else 0, o['number'] if o else 0) + 1; since = up['key_since'] if up else number
        if up and up['key']['kid'] != kid(s.key):
            old = {'kid': up['key']['kid'], 'since': since}; since = number
            if s.old and kid(s.old) == old['kid']: keys.append(s.old)
        lines = s.lines(); h, name, blobs = heads(lines); s.blobs.update(blobs)
        b = doc('seal', installation=INSTALLATION, number=number, at=s.at(), clock='agreed', seal_before=H(up) if up else None, passkeys='never', chains=[{'replica': s.live, **s.line(s.live)}],
                authority=None, removals=[], heads=h, heads_blob=name, key={'kid': kid(s.key), 'x': x(s.key)}, key_since=since, key_before=old, restore=restore)
        s.lists[H(b)] = lines; previous = H(s.seals[-1]) if s.seals else H(doc('stream_start', kind='seals', id='_'))
        s.seals.append(s.event('seals', len(s.seals) + 1, sign(b, *keys), previous, s.live)); s.waiting.append((s.seals[-1], list(left))); s.copy()
    def copy(s):
        if s.place != 'read': return
        for e, left in s.waiting:
            b = e['body']; now = s.lists[H(b)]; there = {H(f['seal']['body']): f for f in s.out.values()}; up = there.get(b['seal_before'])
            whole = bool(b['restore']) or not up or up['list'] == 'none' or now is None; was = {(l['kind'], l['id']): l for l in s.lists.get(b['seal_before']) or []}
            s.out[b['number'], e['replica']] = doc('outside_seal', seal=e, list='none' if now is None else 'whole' if whole else 'changes', lines=sorted((l for l in now or [] if whole or was.get((l['kind'], l['id'])) != l), key=lambda l: (l['kind'], l['id'])), left=[] if now is None else left, authority=[], removals=[])
        s.waiting = []
    def expire(s, replica, n):                                            # FMT-4.4: where it begins, the seal that says it, and what is before n goes
        gone = [e for e in s.chains[replica] if e['n'] <= n]; s.points[replica] = doc('audit_checkpoint', installation=INSTALLATION, replica=replica, n=n, hash=H(gone[-1]), at=s.at()); s.seal(); s.chains[replica] = s.chains[replica][len(gone):]
    def forget(s, replica): l = next(l for l in s.lines() if l['id'] == replica); s.act('stream.expired', result='begun', path='streams/audit/' + replica, number=l['n'], hash=l['hash']); del s.chains[replica]; s.seal(left=[{**l, 'why': 'expired'}]); s.act('stream.expired', path='streams/audit/' + replica, number=l['n'], hash=l['hash'])

def links(b):                                                             # the seals that a seal names, and so signs
    r = b['restore'] or {}; return [h for h in (b['seal_before'], (r.get('outside') or {}).get('hash')) if h]
mine = lambda b: thumb(b['key']['x']) == b['key']['kid'] and good(b, b['key']['x'])
def believed(seals, accepted):
    """FMT-4.11, 1. `seals` by hash. Forwards from what was accepted, and backwards from what is believed; never forwards again from
    what is only believed backwards: a key that was replaced signs nothing new. What a seal with `restore` names, it answers for."""
    both = lambda b: b['key_before'] and good(b, b['key']['x']) and any(e['kid'] == b['key_before']['kid'] for e in b['signatures'])
    def passes(b, up):                                                    # from the seal `up` to `b`, that names it, or the other way
        if b['key']['kid'] == up['key']['kid']: return True
        return both(b) and b['key_before']['kid'] == up['key']['kid'] and good(b, up['key']['x'])
    front = set(); more = True
    while more:
        new = {h for h, b in seals.items() if h not in front and mine(b) and (b['key']['kid'] in accepted or any(u in front and passes(b, seals[u]) for u in links(b)))}
        front |= new; more = bool(new)
    back = set(front); todo = list(front)
    while todo:
        b = seals[todo.pop()]
        for h in links(b):
            if h in seals and h not in back and mine(seals[h]) and (b['restore'] or passes(b, seals[h])): back.add(h); todo.append(h)
    return back

def verify(s, *accepted, storage=True, outside=True):
    """FMT-4.11. It gives the first thing broken of each part, and what is always told."""
    say = lambda form, path, why, **facts: {'form': form, 'about': path, **facts, 'why': why}   # the text of NUC_AUD_BROKEN, its path and its facts
    told = []; faults = []; files = s.out if outside else {}; stored = s.seals if storage else []
    copies = [f['seal']['body'] for f in files.values()] + [e['body'] for e in stored]; everything = {H(b): b for b in copies}
    worth = {}
    def right(b):                                                           # its own key, and the one that it changes, if the seal before is there
        k = H(b), json.dumps(b['signatures']); up = everything.get(b['seal_before'])
        if k not in worth: worth[k] = mine(b), bool(b['key_before'] and up and good(b, up['key']['x']))
        return worth[k]
    for b in copies:                                                        # of two with one hash, the one whose signatures are right
        if right(b) > right(everything[H(b)]): everything[H(b)] = b
    trust = believed(everything, set(accepted)); trusted = lambda b: H(b) in trust and right(b)[0] and right(b) == right(everything[H(b)])  # each copy by its own signatures
    def alone(b, path):                                                     # what a seal says by itself, and of the one before it
        r = b['restore']; o = r and r['outside']; up = everything.get(b['seal_before'])
        if b['installation'] != INSTALLATION: return say('altered', path, 'of another')
        if not trusted(b): return say('key', path, 'a key that nobody accepted', number=b['number'], kid=b['key']['kid'])
        if r and r['order'] == 'none': return say('cut', path, 'cut', number=up['number'] if up else 0, outside=o['number'])
        if up and (b['key_before']['kid'] if b['key_before'] else b['key']['kid']) != up['key']['kid']: return say('altered', path, 'a change of key that it does not say')
        if (up or not b['seal_before']) and b['number'] != max(up['number'] if up else 0, o['number'] if o else 0) + 1: return say('altered', path, 'its number')
    previous = H(doc('stream_start', kind='seals', id='_')); before = None; seals_bad = []; since = ''
    for i, e in enumerate(stored):                                         # 2: the seals, in order
        b = e['body']; at = f"seal {b['number']}"; r = b['restore']; path = f'streams/seals/_/{i + 1:012}'
        if e['n'] != i + 1 and all(f['n'] != i + 1 for f in stored): bad = say('missing', path, 'its place')
        elif e['n'] != i + 1 or e['previous'] != previous: bad = say('altered', path, 'its place')
        elif b['seal_before'] != (H(before) if before else None): bad = say('altered', path, 'does not follow')
        elif r and r['order'] == 'joined' and trusted(b) and r['outside']['at'] > since: bad = say('cut', path, 'it joins what came after the restore', number=before['number'] if before else 0, outside=r['outside']['number'])
        else: bad = alone(b, path)
        if r and r['order'] != 'joined': since = b['at']
        if bad: seals_bad.append(bad)
        if b['key_before']: told.append(f"{at}: change of key{'' if len(b['signatures']) == 2 else ', which the old one did not sign'}")
        if r: told.append(f"{at}: {r['order']}")
        previous = H(e); before = b
    faults += seals_bad[:1]; ends = {}; ended = set(); whole = not before
    if storage and before and H(before) in trust:                          # 3: the heads of the last one
        i = s.blobs.get(before['heads_blob']); lines = []; heads_bad = []
        if not i or H(i) != before['heads']: heads_bad.append(say('altered' if i else 'missing', 'blobs/seals/_/' + before['heads_blob'], 'the index of the heads'))
        else:
            for p in i['parts']:
                h = s.blobs.get(p['blob'])
                if not h or H(h) != p['hash']: heads_bad.append(say('altered' if h else 'missing', 'blobs/seals/_/' + p['blob'], 'a part of the heads'))
                else: lines += h['lines']
        faults += heads_bad[:1]; whole = not heads_bad
        ended = {l['id'] for l in lines}; ends = {l['id']: l for l in lines} | {c['replica']: {**c, 'id': c['replica']} for c in before['chains']}
    def chain(r):                                                          # 4: one chain
        c = s.chains.get(r); last = None; place = lambda n: f'streams/audit/{r}/{n:012}'
        if not c: return say('missing', f'streams/audit/{r}', 'is not there')
        n = c[0]['n']; prev = c[0]['previous']; end = ends.get(r); start = c[0]['body']
        first = end['first'] if end else 1
        if (end or whole) and n > first: return say('altered' if any(e['n'] == first for e in c) else 'missing', place(first), 'its beginning')
        if n == 1 and (prev != H(start) or (start.get('replica'), start.get('installation')) != (r, INSTALLATION)): return say('altered', place(n), 'its beginning')
        for e in c:
            if e['n'] > n and all(f['n'] != n for f in c): return say('missing', place(n), 'its place')
            if e['n'] != n or e['previous'] != prev or (e['kind'], e['replica']) != ('audit', r) or last == 'service.stopped': return say('altered', place(n), 'its place')
            prev = H(e); n += 1; last = e['body'].get('act')
            if end and e['n'] == end['n'] and prev != end['hash']: return say('altered', place(e['n']), 'not what the seal says')
        if end and n <= end['n']: return say('missing', place(n), 'its end')
        if r in ended and n - 1 > end['n']: return say('altered', place(end['n'] + 1), 'it had ended')
        if not end and whole or end and n - 1 > end['n']: told.append(f'chain {r}: not sealed yet')
    if storage: faults += [f for f in map(chain, sorted(set(s.chains) | set(ends))) if f]
    lists = {}; bad = {}                                                   # 5: the outside place, by number and branch
    def rebuilt(f):
        """What is wrong in the list of a file, whatever its seal is worth. With the one before there and its list wrong, that one says it."""
        b = f['seal']['body']; up = b['seal_before']; was = lists.get(up); key = lambda l: (l['kind'], l['id'])
        if (f['authority'] and not b['authority']) or (f['removals'] and not b['removals']): return 'events that its seal does not name'
        if any(len({key(l) for l in f[w]}) < len(f[w]) for w in ('lines', 'left')): return 'a line twice'
        if f['list'] == 'none': return 'its list' if f['lines'] or f['left'] else None
        if f['list'] == 'changes' and was is None: return None if up in wrong else 'the one before is not there'
        if f['left'] and not up: return 'its list'                          # before the first one there was nothing that could leave
        now = {} if f['list'] == 'whole' else dict(was)
        for l in f['left']:
            if was is not None and was.get(key(l)) != {a: l[a] for a in ('kind', 'id', 'first', 'n', 'hash')}: return 'its list'
            now.pop(key(l), None)
        for l in f['lines']: now[key(l)] = l
        if set(was or {}) - set(now) - {key(l) for l in f['left']} or heads(now.values())[0] != b['heads']: return 'its list'
        lists[H(b)] = now
    wrong = {}; here = {}                                                  # the seals with a file whose list is wrong; and by file, what is wrong
    for k in sorted(files):
        if w := rebuilt(files[k]): here[k] = w; wrong[H(files[k]['seal']['body'])] = w
        elif H(files[k]['seal']['body']) not in lists and files[k]['list'] == 'changes': wrong[H(files[k]['seal']['body'])] = None
    def one(k, f):
        b = f['seal']['body']; at = f'outside {k[0]}'; path = f'outside/{k[0]:012}-{k[1]}.json'; h = H(b); up = b['seal_before']; r = b['restore']
        if (b['number'], f['seal']['replica']) != k: return say('altered', path, 'its name')
        if h not in trust and h in fine: return None                         # not joined yet: it is told, and believed when it is joined
        if not storage and alone(b, path): return alone(b, path)
        if not trusted(b): return say('key', path, 'a key that nobody accepted', number=b['number'], kid=b['key']['kid'])
        if storage and any(H(e['body']) == h and trusted(e['body']) and H(e) != H(f['seal']) for e in stored): return say('altered', path, 'another')
        if r and r['outside'] and r['outside']['hash'] not in there: return say('altered', path, 'the one that it names is not there')
        if r and r['order'] == 'joined' and up not in there: return say('altered', path, 'the one before is not there')
        if up not in there: told.append(f'{at}: the outside copy begins here')
        if k in here: return say('altered', path, here[k])
    there = {H(f['seal']['body']) for f in files.values()}
    fine = set()
    if files:
        names = {H(f['seal']['body']): k for k, f in files.items()}; named = {h for b in everything.values() for h in links(b)}
        def reached(start):
            seen = set(start); todo = list(start)
            while todo:
                for h in links(everything[todo.pop()]):
                    if h in everything and h not in seen: seen.add(h); todo.append(h)
            return seen
        def explained(end, lost):                                          # those that the last restore of this line could not see: they do not come from it
            b = end
            while b and (not b['restore'] or b['restore']['order'] == 'joined'): b = everything.get(b['seal_before'])
            return {h for h in lost if b and b['restore']['place'] != 'read' and everything[h]['at'] <= b['at'] and H(b) not in reached([h])}
        if storage: lost = there - reached([H(e['body']) for e in stored]); fine = explained(before, lost)
        else:                                                              # any of the ends may be the one in use
            tries = []                                                     # the fewest that it does not reach; of two equal, the last by name
            for t in sorted(there - named, key=lambda h: names[h], reverse=True): l = there - reached([t]); tries.append((explained(everything[t], l), l, everything[t]))
            fine, lost, before = min(tries, key=lambda t: (len(t[1] - t[0]), len(t[1])))
        if fine: told.append(f'outside: {len(fine)} not joined yet')
        if lost - fine: k = min(k for k in files if H(files[k]['seal']['body']) in lost - fine); bad.setdefault('', say('cut', f'outside/{k[0]:012}-{k[1]}.json', 'only outside', number=before['number'] if before else 0, outside=max(everything[h]['number'] for h in there)))
        if storage and before and H(before) not in there: told.append(f'outside: it does not have the last seal')
    for k in sorted(files):
        if found := one(k, files[k]): bad.setdefault(k[1], found)
    return faults + list(bad.values()), told

def history():
    s = Nucifraga(key(1)); s.start('r1'); s.act('key.begun', key=kid(s.key)); s.seal(); s.act('damage.found', code='NUC_AUD_BROKEN', path='streams/audit/r0/000000000001'); s.seal()
    s.act('service.stopped'); s.seal(); s.start('r2'); s.seal(); s.command('c1', 'restore.kept'); s.seal(); return s
def ends(r):                                                               # FMT-4.8: the ends outside that this line has not joined, greatest first
    there = {H(f['seal']['body']): f['seal']['body'] for f in r.out.values()}; named = {h for b in there.values() for h in links(b)}; own = []
    for e in r.seals: own = [e['body']] if e['body']['restore'] and e['body']['restore']['order'] != 'joined' else own + [e['body']]
    seen = {H(b) for b in own}; todo = list(own)                          # only through what is outside, so that the outside copy alone says it too
    while todo:
        for h in links(todo.pop()):
            if h in there and h not in seen: seen.add(h); todo.append(there[h])
    return sorted((b for h, b in there.items() if h not in named and h not in seen), key=lambda b: (-b['number'], H(b)))
mark = lambda b: {'number': b['number'], 'hash': H(b), 'at': b['at']}
def restored(s, backup, hand=False, place=None, order='first'):            # what is in place is `backup`; `s.out` goes on
    r = copy.deepcopy(backup); r.key = s.key; r.old = None; r.out = copy.deepcopy(s.out); r.place = place or s.place; r.minute = s.minute; r.waiting = []; rec = None; c = f'c{s.minute}'
    of = dict(backup=sha(b'index'), backup_at='2027-01-01T00:09:00.000Z'); said = dict(backup=None, backup_at=None) if hand or order == 'undo' else of
    if not hand: rec = r.command(c, 'restore.undone', version='0.2.0', order='undo') if order == 'undo' else r.command(c, 'restore.done', version='0.2.0', order=order, **of)
    r.start(f'r{s.minute}'); there = {H(f['seal']['body']): f['seal']['body'] for f in r.out.values()}; named = {h for b in there.values() for h in links(b)}
    e = sorted((b for h, b in there.items() if h not in named), key=lambda b: (-b['number'], H(b))) if r.place == 'read' else []
    r.seal(restore=doc('restore', order='none' if hand else order, record=rec and {'replica': c, 'n': rec['n'], 'hash': H(rec)}, **said,
        outside=mark(e[0]) if e else None, place='some' if e[1:] else r.place))
    if e[1:]: join(r)
    return r
def join(r, most=99):                                      # the place answers again (FMT-4.8)
    r.place = 'read'; r.copy()
    while most and (e := ends(r)):
        most -= 1; since = max((b['at'] for b in (f['body'] for f in r.seals) if b['restore'] and b['restore']['order'] != 'joined'), default='')
        r.seal(restore=doc('restore', order='joined' if e[0]['at'] <= since else 'none', record=None, backup=None, backup_at=None, outside=mark(e[0]), place='some' if e[1:] else 'read'))
def random_histories(many, seed=1):
    """Honest ones: whatever is ordered, and whenever the place answers, all of it verifies in the three ways, with only the key of
    now. What is outside does not know a key that began while it did not answer: there, with all of them."""
    import random
    d = random.Random(seed); ways = [{}, {'storage': False}, {'outside': False}]
    for _ in range(many):
        s = Nucifraga(key(1)); s.place = d.choice(['read', 'read', 'none']); s.start('r1'); s.seal(); kept = [copy.deepcopy(s)]; before = None; said = []; keys = 1
        for _ in range(d.randint(3, 9)):
            do = d.choice(['act', 'act', 'silent', 'read', 'backup', 'restore', 'undo', 'start', 'key', 'expire']); said.append(do)
            if do == 'act': s.act('damage.found', code='NUC_AUD_BROKEN', path='format'); s.seal()
            elif do == 'silent': s.place = d.choice(['silent', 'none'])
            elif do == 'read': join(s, d.choice([0, 1, 99]))
            elif do == 'backup': kept.append(copy.deepcopy(s))
            elif do == 'restore': before = copy.deepcopy(s); s = restored(s, d.choice(kept))
            elif do == 'undo' and before: s, before = restored(s, before, order='undo'), None
            elif do == 'start': s.start(f'r{s.minute}'); s.seal()
            elif do == 'key' and keys < 4 and s.key: keys += 1; s.key, s.old = key(keys), s.key; s.start(f'r{s.minute}'); s.seal()
            elif do == 'expire':
                if old := [r for r, c in s.chains.items() if r != s.live and len(c) > 1]: s.expire(old[0], s.chains[old[0]][0]['n'])
            for way in ways:
                if way.get('storage', True) or s.out: known = [kid(s.key)] if way.get('storage', True) or not s.waiting and not ends(s) else [kid(key(i)) for i in range(1, 5)]; got, told = verify(s, *known, **way); assert not got, (said, way, got, told)
        if not s.waiting and not ends(s) and len(s.seals) > 1:             # and with its end cut only in the storage, none does
            every = [kid(key(i)) for i in range(1, 5)]; s.seals = s.seals[:d.randint(1, len(s.seals) - 1)]; assert verify(s, *every)[0], ('cut', said)
            s.start(f'r{s.minute}'); s.seal(); join(s); assert verify(s, *every)[0], ('cut, and the service went on', said)

def files(s):
    """What there is in each place (FMT-3.1, FMT-4.5). Batches of two events, named by the place that they have."""
    proved = lambda text: sha(text.encode()) + '\n' + text; one = proved(INSTALLATION + '\n')
    storage = {'format': 'nucifraga 2\n', 'installation': one}
    for folder, events in [('audit/' + r, c) for r, c in s.chains.items()] + [('seals/_', s.seals)]:
        numbers = [e['n'] for e in events]; batches = []                       # one that jumps begins a batch, and one exchanged is in the place of another
        for i, e in enumerate(events):
            if batches and len(batches[-1][1]) < 2 and (numbers != sorted(numbers) or e['n'] == numbers[i - 1] + 1): batches[-1][1].append(e)
            else: batches.append((numbers[0] + i if numbers != sorted(numbers) else e['n'], [e]))
        for n, b in batches: storage[f'streams/{folder}/{n:012}'] = proved(canon(b).decode())
    for r, p in s.points.items():
        if r in s.chains: storage[f"streams/audit/{r}/checkpoint-{p['n']:012}"] = proved(canon(p).decode())
    for name, d in s.blobs.items(): storage[f'blobs/seals/_/{name}'] = '\n' + canon(d).decode()
    return storage, {'installation': one, **{f'{n:012}-{r}.json': canon(f).decode() for (n, r), f in s.out.items()}} if s.out else {}
def write_cases(cases):
    """The contents apart, each one once: the cases share most of them."""
    contents = {}; put = lambda d: {p: contents.setdefault(t, len(contents)) for p, t in sorted(d.items())}; all = []
    for name, s, keys, k, found, told in cases:
        storage, outside = files(s)
        all.append({'name': name, 'keys': list(keys), 'looks_at': [w for w in ('storage', 'outside') if k.get(w, True)], 'found': [{a: v for a, v in f.items() if a != 'why'} for f in found], 'told': told, 'storage': put(storage), 'outside': put(outside)})
    with open('models/record-cases.json', 'w') as f:
        f.write('{"cases": [\n' + ',\n'.join(json.dumps(c) for c in all) + '\n],\n"contents": [\n' + ',\n'.join(json.dumps(t) for t in contents) + '\n]}\n')

def main():
    k1, k2 = kid(key(1)), kid(key(2)); s = history(); shown = 0; cases = []
    def expect(name, s, found, *keys, **k):
        nonlocal shown
        got, told = verify(s, *(keys or (k1,)), **k); shown += 1; 
        assert bool(got) == found, (name, got, told); cases.append((name, copy.deepcopy(s), keys or (k1,), k, got, told)); print(f"{'found' if found else 'good '} {name}: {'; '.join(f"{g['form']} {g['about']} ({g['why']})" for g in got) or told}")
    expect('history', s, False); expect('only what is outside', s, False, storage=False); expect('only the storage', s, False, outside=False)
    a = copy.deepcopy(s); a.key, a.old = key(2), key(1); a.start('r3'); a.seal(); a.act('damage.found', code='NUC_AUD_BROKEN', path='format'); a.seal(); changed = a; expect('key changed, signed by both', a, False); expect('the same, from outside', a, False, storage=False)
    a = copy.deepcopy(s); a.key = key(2); a.start('r3'); a.seal(); expect('key changed without the old one', a, True); expect('the same, accepting both', a, False, k1, k2); lost = a
    a = Nucifraga(key(1)); a.place = 'none'; a.start('r1'); a.seal(); a.waiting = []; a.place = 'read'; a.act('damage.found', code='NUC_AUD_BROKEN', path='format'); a.seal(); a.start('r2'); a.seal(); expect('the place was given later', a, False); expect('the same, from outside', a, False, storage=False)
    a = copy.deepcopy(s); a.place = 'silent'; a.act('copy.late', code='NUC_AUD_NO_OUTSIDE_COPY', since='2027-01-01T00:20:00.000Z', number=6); a.seal(); a.start('r3'); a.seal(); a.place = 'read'; a.copy(); expect('the place was silent and came back', a, False)
    old = copy.deepcopy(s); s2 = copy.deepcopy(s); s2.act('damage.found', code='NUC_AUD_BROKEN', path='format'); s2.seal(); s2.start('r4'); s2.seal(); r = restored(s2, old); expect('restored', r, False); r.act('damage.found', code='NUC_AUD_BROKEN', path='format'); r.seal(); expect('restored, and it goes on', r, False)
    q = copy.deepcopy(s2); q.place = 'silent'; q = restored(q, old); q.place = 'silent'; expect('restored with the place silent', q, False); q.act('damage.found', code='NUC_AUD_BROKEN', path='format'); q.seal(); j = copy.deepcopy(q); join(j); expect('the place answered: joined', j, False); j.act('damage.found', code='NUC_AUD_BROKEN', path='format'); j.seal(); expect('joined, and it goes on', j, False)
    at = lambda a, n: next(k for k in sorted(a.out) if k[0] == n)
    a = copy.deepcopy(j); del a.out[at(s2, 7)]; expect('joined, and the last file that the join names deleted', a, True)
    a = copy.deepcopy(j); del a.out[next(k for k in a.out if k[0] == 7 and k not in s2.out)]; expect('the same, the one before the join', a, True)
    a = copy.deepcopy(j); a.out = {k: v for k, v in a.out.items() if k in s2.out}; expect('joined, and the whole new line deleted outside, which is told', a, False)
    expect('put back by hand', restored(s2, old, hand=True), True)
    a = copy.deepcopy(old); a.out = s2.out; expect('put back by hand, not started since', a, True)
    a = copy.deepcopy(s); a.expire('r1', 2); expect('its beginning expired', a, False); e = a
    a = copy.deepcopy(e); a.forget('r1'); a.seal(); expect('a whole chain expired', a, False); expect('the same, from outside', a, False, storage=False)
    # attacks, by whoever has the storage and the outside place, and not the key
    a = copy.deepcopy(s); a.chains['r1'][2]['body']['about']['path'] = 'format'; expect('a record altered', a, True)
    c = a.chains['r1']
    for i in range(1, len(c)): c[i]['previous'] = H(c[i - 1])
    expect('the same, every hash calculated again', a, True)
    a = copy.deepcopy(s); del a.chains['r1']; expect('a chain deleted', a, True)
    a = copy.deepcopy(s); a.chains['r1'].pop(); expect('its end cut', a, True)
    a = copy.deepcopy(s); c = a.chains['r1']; c[1], c[2] = c[2], c[1]; expect('two exchanged', a, True)
    a = copy.deepcopy(e); a.points['r1'] = {**a.points['r1'], 'n': 3}; a.chains['r1'].pop(0); expect('more taken from the beginning than the seal says', a, True)
    a = copy.deepcopy(e); del a.points['r1']; expect('without its checkpoint, which only says where to begin', a, False)
    a = copy.deepcopy(s); a.seals.pop(); expect('the last seal cut, outside is there', a, True); expect('the same, without looking outside', a, False, outside=False)
    a = copy.deepcopy(s); a.seals.pop(2); expect('a seal in the middle deleted', a, True)
    a = copy.deepcopy(s); a.key = key(3); f = Nucifraga(key(3)); f.start('r1'); f.seal(); expect('everything made again with another key', f, True)
    a = copy.deepcopy(s); a.out[at(a, 3)] = copy.deepcopy(a.out[at(a, 3)]); a.out[at(a, 3)]['seal']['at'] = '2027-01-09T00:00:00.000Z'; expect('a file outside altered', a, True)
    a = copy.deepcopy(s); a.out[at(a, 5)]['lines'] = []; expect('a line of the list outside taken away', a, True)
    a = copy.deepcopy(s); del a.out[at(a, 1)]; expect('the first file outside deleted, only from outside', a, True, storage=False)
    a = copy.deepcopy(s); del a.out[at(a, 3)]; expect('a file outside deleted in the middle', a, True)
    a = copy.deepcopy(changed); a.seals = [e for e in a.seals if e['body']['number'] > 5]; expect('all before the change of key deleted, with the new key accepted', a, True, k2)
    expect('key changed, and only the new one accepted', changed, False, k2); expect('the same without the old one', lost, True, k2)
    a = copy.deepcopy(changed); a.out = {k: v for k, v in a.out.items() if k[0] > 5}; expect('the same outside', a, True, k1)
    # what somebody without context found in the draft
    q = copy.deepcopy(j); r2 = restored(q, old); expect('the same backup restored again after joining', r2, False); expect('the same, from outside', r2, False, storage=False)
    q = copy.deepcopy(s2); q = restored(q, old, place='silent'); q.act('damage.found', code='NUC_AUD_BROKEN', path='format'); q.seal(); q.place = 'read'; q.copy(); expect('answered, copied and not joined yet', q, False); expect('the same, from outside', q, False, storage=False)
    q2 = restored(q, old, place='silent'); q2.act('damage.found', code='NUC_AUD_BROKEN', path='format'); q2.seal(); join(q2); expect('restored twice in silence, three ends joined', q2, False); expect('the same, from outside', q2, False, storage=False)
    q3 = restored(q, old); assert q3.seals[-1]['body']['restore']['order'] == 'joined'; expect('restored with two ends outside', q3, False)
    a = copy.deepcopy(s2); a.place = 'none'; a = restored(a, old); a.act('damage.found', code='NUC_AUD_BROKEN', path='format'); a.seal(); expect('restored without a place', a, False); join(a); expect('and then given the old one', a, False)
    r3 = restored(changed, old); expect('a backup from before the change of key', r3, False, k2); expect('the same, with the first key', r3, False, k1); expect('the same, from outside', r3, False, k2, storage=False)
    r3 = restored(changed, old, place='silent'); expect('the same in silence', r3, False, k2); join(r3); expect('the same, joined', r3, False, k2)
    a = copy.deepcopy(changed); a.seals.pop(); a.out.pop(max(a.out, key=lambda k: k[0])); a.key = key(1); a.act('damage.found', code='NUC_AUD_BROKEN', path='format'); a.seal(); expect('a key that was replaced goes on signing', a, True, k2)
    a = copy.deepcopy(old); a.out = copy.deepcopy(changed.out); a.place = 'none'; a = restored(a, old); a.key = key(1); a.act('damage.found', code='NUC_AUD_BROKEN', path='format'); a.seal(); expect('the same, from before its change', a, True, k2)
    a = copy.deepcopy(s); a.place = 'silent'; a.act('damage.found', code='NUC_AUD_BROKEN', path='format'); a.seal(); b = copy.deepcopy(a); a.place = 'read'; a = restored(a, b); expect('the backup had a seal that never was outside', a, False); assert len({e['body']['number'] for e in a.seals}) == len(a.seals)
    a = Nucifraga(key(1)); a.out = copy.deepcopy(s.out); a.minute = s.minute; b = Nucifraga(key(1)); a = restored(a, b); expect('a backup of 0.1, without seals', a, False)
    a = copy.deepcopy(s); a.seals = []; a.chains = {}; a.points = {}; expect('the whole record of the storage deleted', a, True)
    a = copy.deepcopy(s); a.act('damage.ended', replica='r1', path='format'); expect('a record added to a chain that ended', a, True)
    a = copy.deepcopy(s); a.forget('r1'); f = next(f for f in a.out.values() if f['left']); f['left'][0]['n'] = 1; expect('a line of those that left, altered', a, True); f['left'] = []; expect('the same, taken away', a, True)
    a = copy.deepcopy(s); f = a.out[at(a, 1)]; f['list'] = 'none'; f['lines'] = []; a.out[at(a, 4)]['lines'] = a.out[at(a, 5)]['lines'] = []; expect('the lists outside emptied', a, True)
    a = copy.deepcopy(s); a.chains['r1'][2]['body']['about']['path'] = 'format'; a.seals[1]['body']['at'] = '2027-01-09T00:00:00.000Z'; got, _ = verify(a, k1); assert len(got) >= 2, got
    a = copy.deepcopy(s); a.seals = a.seals[:3]; a.out = {k: v for k, v in a.out.items() if k[0] < 4}; del a.chains['r2'], a.chains['c1']; expect('the end cut in both places, which nobody can see (THR-8)', a, False)
    # what was found in the correction
    a = copy.deepcopy(changed); a.points['r1'] = doc('audit_checkpoint', installation=INSTALLATION, replica='r1', n=5, hash='0' * 64, at=a.at()); a.chains['r1'] = []; expect('a whole chain taken away with a false checkpoint', a, True, k2)
    n = copy.deepcopy(s); n.place = 'none'; n = restored(n, copy.deepcopy(s)); join(n)
    for _ in range(4): n.act('damage.found', code='NUC_AUD_BROKEN', path='format'); n.seal()
    expect('the newest backup restored without a place, and it goes on', n, False); a = copy.deepcopy(n); a.seals = a.seals[:-3]; expect('and its end cut in the storage', a, True)
    a = copy.deepcopy(j); a.seals = a.seals[:next(i for i, e in enumerate(a.seals) if e['body']['restore']) + 1]; expect('joined, and cut back to the silent restore', a, True)
    a = copy.deepcopy(s); a.place = 'silent'; a.act('damage.found', code='NUC_AUD_BROKEN', path='format'); a.seal(); b = copy.deepcopy(a); a = restored(a, old, place='read'); a = restored(a, b, order='undo'); expect('a restore undone, with a seal that was not outside', a, False); expect('the same, from outside', a, False, storage=False)
    a = restored(s2, old, place='silent'); a.key, a.old = key(2), key(1); a.start('r7'); a.seal(); join(a); expect('the key changed between the silence and joining', a, False, k2); expect('the same, from outside', a, False, k2, storage=False)
    r3 = restored(changed, old); expect('a backup from before the change of key, without looking outside', r3, False, k2, outside=False)
    a = copy.deepcopy(old); a.out = copy.deepcopy(s2.out); a.place = 'silent'; a.start('r8'); a.seal(); join(a); expect('put back by hand in silence, and it answers', a, True)
    a = copy.deepcopy(s); a.act('service.stopped'); a.seal(); a.act('damage.ended', path='format'); expect('a record added after the stop', a, True)
    a = copy.deepcopy(s); a.place = 'silent'; a.act('damage.found', code='NUC_AUD_BROKEN', path='format'); a.seal(); a.lists[H(a.seals[-1]['body'])] = None; a.act('damage.found', code='NUC_AUD_BROKEN', path='format'); a.seal(); a.place = 'read'; a.copy(); expect('the place was away for more than 90 days', a, False); expect('the same, from outside', a, False, storage=False)
    a = copy.deepcopy(s); a.out = {}; a.act('damage.found', code='NUC_AUD_BROKEN', path='format'); a.seal(); expect('the place was emptied', a, False)
    b = Nucifraga(key(1)); b.start('r1'); b.seal(); old1 = copy.deepcopy(b); b = restored(b, old1, place='none'); b.start('r7'); b.seal(); b = restored(b, copy.deepcopy(b), place='none', order='undo'); join(b); expect('restored twice without a place, which is given later', b, False)
    a = copy.deepcopy(b); a.seals = a.seals[:2]; expect('the same, cut until its first restore', a, True); a.start('r8'); a.seal(); join(a); expect('the same, and the service went on', a, True)
    c = copy.deepcopy; paths = lambda s, *keys, **k: [(f['form'], f['about']) for f in verify(s, *(keys or (k1,)), **k)[0]]
    def exactly(name, s, *found, keys=(), **k): expect(name, s, bool(found), *keys, **k); assert paths(s, *keys, **k) == list(found), (name, paths(s, *keys, **k))
    a = c(s); del a.chains['r1'][2:4]; exactly('two records in the middle deleted', a, ('missing', 'streams/audit/r1/000000000003'))
    parts = {p['part']: p['blob'] for p in s.blobs[s.seals[-1]['body']['heads_blob']]['parts']}; of = {l['id']: parts[n] for n, b in parts.items() for l in s.blobs[b]['lines']}
    a = c(s); del a.blobs[of['c1']]; exactly('a part of the heads deleted', a, ('missing', 'blobs/seals/_/' + of['c1'])); del a.chains['r1']; exactly('the same, and a chain that another part names', a, ('missing', 'blobs/seals/_/' + of['c1']), ('missing', 'streams/audit/r1'))
    a = c(e); index = a.seals[-1]['body']['heads_blob']; del a.blobs[index]; exactly('the index deleted, with a beginning that expired', a, ('missing', 'blobs/seals/_/' + index))
    a = c(e); a.points['r1']['hash'] = sha(b'false'); exactly('a false checkpoint, which proves nothing', a)
    a = c(e); a.key = key(3); a.start('r9'); a.seal(); n = a.seals[-1]['n']; exactly('the last seal with a strange key, with a beginning that expired', a, ('key', f'streams/seals/_/{n:012}'), ('key', f"outside/{a.seals[-1]['body']['number']:012}-r9.json"))
    a = c(s); a.chains['zz'] = c(a.chains['r1'][:3]); exactly('a chain copied with another name', a, ('altered', 'streams/audit/zz/000000000001'))
    a = c(s); b = a.seals[-1]['body']; b['seal_before'] = sha(b'false'); a.seals[-1]['body'] = sign({k: v for k, v in b.items() if k != 'signatures'}, key(3)); exactly('a seal with two things broken: the first is said', a, ('altered', 'streams/seals/_/000000000005'), outside=False)
    a = c(s); b = c(s); a.start('ra'); a.seal(); b.start('rb'); b.act('damage.found', code='NUC_AUD_BROKEN', path='format'); b.seal(); a.out.update(b.out); exactly('two ends of the same length, only from outside', a, ('cut', 'outside/000000000006-ra.json'), storage=False)
    # what the reviews of the first program that verifies found
    a = c(s); q = a.chains['r1']; q[0], q[1] = q[1], q[0]; exactly('the first two exchanged', a, ('altered', 'streams/audit/r1/000000000001'))
    zero = lambda b: b['signatures'][0].update(value=b64(bytes(64))); k = at(s, 3); path = lambda r: f'outside/{k[0]:012}-{r}.json'
    for bad in ('aa', 'zz'):
        a = c(s); f = a.out[(k[0], bad)] = c(a.out[k]); f['seal']['replica'] = bad; zero(f['seal']['body']); exactly(f'a seal outside twice, one with a false signature: {bad}', a, ('key', path(bad)), storage=False)
    a = c(s); a.seals[-1] = c(a.seals[-1]); zero(a.seals[-1]['body']); exactly('a false signature in the storage, and the same seal good outside', a, ('key', 'streams/seals/_/000000000005'))
    a = c(s); f = a.out[at(a, 5)]; f['lines'].insert(0, {**f['lines'][0], 'n': 99999}); exactly('a false line before the true one', a, ('altered', f"outside/{5:012}-{at(s, 5)[1]}.json"))
    a = c(s); f = a.out[at(a, 5)]; f['authority'] = [{**c(a.seals[0]), 'kind': 'authority'}]; exactly('an event of authority that the seal does not name', a, ('altered', f"outside/{5:012}-{at(s, 5)[1]}.json"))
    # and its second pass: the old signature of a change, by copy; and what is wrong in an outside file, by file
    b = c(changed); k = next(k for k in sorted(b.out) if b.out[k]['seal']['body']['key_before']); old = lambda d: next(z for z in d['signatures'] if z['kid'] == d['key_before']['kid']).update(value=b64(bytes(64))); path = lambda r: f'outside/{k[0]:012}-{r}.json'
    a = c(b); f = a.out[(k[0], 'aa')] = c(a.out[k]); f['seal']['replica'] = 'aa'; old(f['seal']['body']); exactly('a change of key outside twice, one with the old signature false', a, ('key', path('aa')), storage=False)
    a = c(b); i = next(i for i, e in enumerate(a.seals) if e['body']['key_before']); del a.seals[i + 1:]; a.out = {z: f for z, f in a.out.items() if z[0] <= k[0]}; a.seals[i] = c(a.seals[i]); old(a.seals[i]['body']); exactly('the old signature false in the storage, and good outside', a, ('key', f'streams/seals/_/{i + 1:012}'))
    k = at(s, 3); a = c(s); f = a.out[(k[0], 'aa')] = c(a.out[k]); f['seal']['replica'] = 'aa'; f['authority'] = [{**c(a.seals[0]), 'kind': 'authority'}]; exactly('the same seal outside twice, one with events that it does not name', a, ('altered', path('aa')), storage=False)
    k = at(s, 1); a = c(s); f = a.out[k]; assert not f['seal']['body']['seal_before']; f['list'] = 'whole'; f['left'] = [{'kind': 'audit', 'id': 'r9', 'first': 1, 'n': 7, 'hash': sha(b'never'), 'why': 'expired'}]; exactly('the first one says that a chain left, and there was none before', a, ('altered', path(k[1])))
    random_histories(int(sys.argv[sys.argv.index('--random') + 1]) if '--random' in sys.argv else 300, int(sys.argv[-1]) if '--random' in sys.argv else 1)
    print(shown, 'cases')
    if '--examples' in sys.argv:
        write_cases(cases)
        seal = s.seals[-1]['body']; i = s.blobs[seal['heads_blob']]
        found = {'seal': seal, 'heads_index': i, 'heads': s.blobs[i['parts'][0]['blob']], 'outside_seal': s.out[at(s, 5)], 'audit_start': s.chains['r1'][0]['body'], 'audit_record': s.chains['r1'][3]['body'],
                 'audit_checkpoint': e.points['r1'], 'restore': r.seals[-2]['body']['restore'], 'work': doc('work', state='ended', found=['streams/audit/r0/000000000001']),
                 'keys': doc('keys', keys=[{'kty': 'OKP', 'crv': 'Ed25519', 'x': x(key(1)), 'kid': k1, 'alg': 'Ed25519', 'use': 'sig', 'from': s.seals[0]['body']['at'], 'until': None}])}
        more = {('seal', 'first'): s.seals[0]['body'], ('seal', 'key-changed'): changed.seals[-2]['body'], ('seal', 'restored'): r.seals[-2]['body']}
        import os
        for (n, w), d in ({(n, 'simplest'): d for n, d in found.items()} | more).items():
            p = f'contracts/examples/nucifraga.{n}-1/valid'; os.makedirs(p, exist_ok=True)
            with open(f'{p}/{w}.json', 'w') as f: f.write(json.dumps(d, indent=2, ensure_ascii=False) + '\n')
if __name__ == '__main__': main()
