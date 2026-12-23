"""Signatures, administrators, recovery keys and the brake, explored in every order of events.
Each protection is also run without it: that run must fail, or the model proves nothing.
Rules APR-4.11, APR-4.15 to 4.18, MND-2.6, RUN-6.1. Not modelled: a page altered by the service while a
person signs (admitted in THR-8), nor retries with a lost answer (RUN-3.6 has its own model)."""
from collections import deque

def explore(init, nxt):
    seen, todo, found = {init: None}, deque([init]), {}
    while todo:
        s = todo.popleft()
        for a, n, bad in nxt(s):
            if bad and bad not in found:
                tr, x = [a], s
                while seen[x]: x, b = seen[x]; tr.append(b)
                found[bad] = tr[::-1]
            if n not in seen: seen[n] = (s, a); todo.append(n)
    return seen, found

# 1. One act of two calls to a module, ordered twice in time. The service is hostile: presents any signature.
def signature(bound, spend, expires, sign_last):
    # phase[k]: 0 none, 1 signed, 2 cancelled ; ran: set (order, call) ; target per call ; spent ; now ; signed at
    init = ((0, 0), frozenset(), (0, 0), frozenset(), 0, (9, 9))
    def nxt(s):
        ph, ran, tg, spent, now, at = s
        for k in (0, 1):
            put = lambda t, v: tuple(v if j == k else t[j] for j in (0, 1))
            if ph[k] == 0 and tg == (0, 0) and (k == 0 or ph[0] == 2 or {(0, 0), (0, 1)} <= ran):
                yield f'sign {k}', (put(ph, 1), ran, tg, spent, now, put(at, now)), None
            # with the signature last there is nothing to cancel after it
            if ph[k] == 1 and now == at[k] and not sign_last and not any(x[0] == k for x in ran):
                yield f'cancel {k}', (put(ph, 2), ran, tg, spent, now, at), None
            for c in (0, 1):
                if ph[k] == 0 or tg[c]: continue
                ident = (k if bound else 'act',) + ((c,) if spend == 'call' else ())
                if spend and ident in spent: continue
                if expires and now > at[k] + 1: continue
                bad = 'an old signature ran again' if (k, c) in ran else 'ran after a cancel' if ph[k] == 2 else None
                yield f'call {c} with signature {k}', (ph, ran | {(k, c)}, tuple(1 if j == c else tg[j] for j in (0, 1)),
                       spent | {ident} if spend else spent, now, at), bad
        if any(tg): yield 'person undoes it', (ph, ran, (0, 0), spent, now, at), None
        if now < 4: yield 'time', (ph, ran, tg, spent, now + 1, at), None
    seen, found = explore(init, nxt)
    if not any({(0, 0), (0, 1)} <= s[1] for s in seen): found['the two calls of one order can never finish'] = []
    if not any({(0, 0), (0, 1), (1, 0), (1, 1)} <= s[1] for s in seen): found['a second legitimate order can never run'] = []
    return seen, found

# 2. Administrators. The provider is hostile; M is an employee with a passkey of their own.
def administrator(accept, ends, from_acceptance=True):
    # in the group, hours in it, accepted, hours accepted, does the company want M as administrator
    def nxt(s):
        g, hg, a, ha, want = s
        if not g: yield 'provider puts M in the group', (1, 0, a, ha, want), None
        if not a and g: yield 'an administrator accepts M by signature', (g, hg, 1, 0, 1), None
        if g and want: yield 'the company takes M out of the group', (0, 0, 0 if ends else a, 0 if ends else ha, 0), None
        if a and want: yield 'an administrator withdraws M by signature', (g, hg, 0 if ends else a, 0, 0), None
        if hg < 24 or ha < 24: yield '24 h', (g, 24 if g else 0, a, 24 if a else 0, want), None
        ok = g and (not accept or a) and ((ha if from_acceptance else hg) >= 24 if accept else True)
        if ok: yield 'M signs the policy', s, None if want and ha >= 24 else 'M governs without being wanted, or before 24 h'
    seen, found = explore((0, 0, 0, 0, 0), nxt)
    return seen, found

# 3. A thief with the recovery code of an administrator. The owner is told and cancels within 24 h.
def recovery(wait_covers_power, falls_together):
    # stolen key: 0 none 1 alive 2 cancelled ; hours ; accomplice accepted ; 
    def nxt(s):
        k, h, acc = s
        if k == 0: yield 'thief registers a key with the code', (1, 0, acc), None
        if k == 1 and h < 24: yield 'owner cancels the key', (2, h, 0 if falls_together else acc), None
        if k == 1 and not acc and (h >= 24 or not wait_covers_power): yield 'stolen key accepts an accomplice', (k, h, 1), None
        if k == 2 and h < 24: yield 'time', (k, 24, acc), None         # the owner always cancels in time (assumption)
        if k == 2 and acc: yield 'accomplice signs the policy', s, 'the accomplice governs after the key was cancelled'
    return explore((0, 0, 0), nxt)

# 4. The brake lives in another place than the mandate, and each replica sees it late.
def brake(confirm_all, stop_in_stream):
    # brake on, told to the person as in force, views of the two replicas, mandate stopped, replica phase, stop seen
    def nxt(s):
        b, told, v, st, ph = s
        if not b: yield 'administrator brakes', (1, 0 if confirm_all else 1, v, st, ph), None
        if b and not told and v == (1, 1): yield 'shown as in force', (b, 1, v, st, ph), None
        if not st: yield 'person stops the mandate', (b, told, v, 1, ph), None
        for i in (0, 1):
            rep = lambda t, x: tuple(x if j == i else t[j] for j in (0, 1))
            if b and not v[i]: yield f'replica {i} sees the brake', (b, told, rep(v, 1), st, ph), None
            if ph[i] == 0 and not st: yield f'replica {i} reads the mandate', (b, told, v, st, rep(ph, 1)), None
            if ph[i] == 1 and not v[i] and (not stop_in_stream or not st):
                yield f'replica {i} starts', (b, told, v, st, rep(ph, 2)), 'started with the brake shown as in force' if told else 'started after the stop' if st else None
    return explore((0, 0, (0, 0), 0, (0, 0)), nxt)

RUNS = [
 ('signature: nothing', lambda: signature(0, None, 0, 0), False),
 ('signature: expiry only', lambda: signature(0, None, 1, 0), False),
 ('signature: once, but not bound to its proposal', lambda: signature(0, 'call', 1, 1), False),
 ('signature: once for the whole envelope', lambda: signature(1, 'envelope', 1, 1), False),
 ('signature: bound, each call once, but signed before the wait', lambda: signature(1, 'call', 1, 0), False),
 ('signature: bound, each call once, signed last', lambda: signature(1, 'call', 1, 1), True),
 ('administrator: by the group', lambda: administrator(0, 0), False),
 ('administrator: accepted, without end', lambda: administrator(1, 0), False),
 ('administrator: accepted, 24 h counted from the group', lambda: administrator(1, 1, False), False),
 ('administrator: accepted, with end, 24 h from the acceptance', lambda: administrator(1, 1), True),
 ('recovery: the new key can give power at once', lambda: recovery(0, 0), False),
 ('recovery: it signs nothing for 24 h, and what it signed falls with it', lambda: recovery(1, 1), True),
 ('brake: shown at once', lambda: brake(0, 1), False),
 ('mandate: the stop is not in its stream', lambda: brake(1, 0), False),
 ('brake shown when all replicas have it; stop in the stream', lambda: brake(1, 1), True)]
wrong = 0
for name, f, safe in RUNS:
    seen, found = f(); wrong += (not found) != safe
    print(f'{name}: {len(seen)} states;', 'no violation' if not found else '')
    for k, v in found.items(): print('    ', k, ':', ' -> '.join(v) or '-')
print('EVERY RUN AS EXPECTED' if not wrong else f'{wrong} RUNS NOT AS EXPECTED')
