"""Signatures, administrators, recovery keys and the brake, explored in every order of events.
Each protection is also run without it: that run must fail, or the model proves nothing.
Rules APR-4.11, APR-4.14 to 4.16, APR-4.18, APR-4.19, MND-2.7, RUN-6.1, FMT-4.3, FMT-4.7. Not modelled: a page
altered by the service while a person signs (admitted in THR-8), successors (APR-4.17), nor retries with a
lost answer (`effect_protocol.py`)."""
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

# 3. A thief with the recovery code of an administrator. The owner notices at any time, also after the wait.
def recovery(waits, falls_together):
    # key: 0 none 1 alive 2 cancelled ; hours ; accomplice accepted
    def nxt(s):
        k, h, acc = s
        if k == 0: yield 'thief registers a key with the code', (1, 0, acc), None
        if k == 1: yield 'owner cancels the key', (2, h, 0 if falls_together else acc), None
        if k == 1 and h < 24: yield '24 h', (k, 24, acc), None
        if k == 1 and not acc and (h >= 24 or not waits):
            yield 'stolen key accepts an accomplice', (k, h, 1), None if h >= 24 else 'power given before the owner had 24 h to notice'
        if k == 2 and acc: yield 'accomplice signs the policy', s, 'the accomplice governs after the key was cancelled'
    return explore((0, 0, 0), nxt)

# 4. The brake lives in another stream than what runs. Two acts of two calls: one approved, one still open. A
# replica checks, may sleep for any time, and then writes; its write fails if that act's stream moved.
def brake(writes_pause, reads_each_time):
    # brake, acts ((approved, calls, paused, version) x2), shown in force, what each replica has checked
    def nxt(s):
        b, acts, told, pc = s
        put = lambda t, i, x: tuple(x if j == i else t[j] for j in (0, 1))
        if not b: yield 'administrator brakes', (1, acts, told, pc), None
        for a in (0, 1):
            ap, n, pa, ver = acts[a]
            if b and writes_pause and ap and n < 2 and not pa: yield f'pause in act {a}', (b, put(acts, a, (ap, n, 1, ver + 1)), told, pc), None
            for r in (0, 1):
                if pc[r] is None and not pa and n < 2 and (not b or not reads_each_time):
                    yield f'replica {r} checks act {a}', (b, acts, told, put(pc, r, (a, ver))), None
        for r in (0, 1):
            if pc[r]:
                a, ver = pc[r]; ap, n, pa, now = acts[a]; free = put(pc, r, None)
                if ver != now: yield f'replica {r} is refused', (b, acts, told, free), None
                elif not ap: yield f'replica {r} writes the approval of act {a}', (b, put(acts, a, (1, n, pa, now + 1)), told, free), None
                else: yield f'replica {r} starts call {n + 1} of act {a}', (b, put(acts, a, (1, n + 1, pa, now + 1)), told, free), 'started with the brake shown as in force' if told else None
        if b and not told and all(not x[0] or x[1] == 2 or x[2] or not writes_pause for x in acts): yield 'shown as in force', (b, acts, 1, pc), None
    return explore((0, ((1, 0, 0, 0), (0, 0, 0, 0)), 0, (None, None)), nxt)

# 5. `enroll --replace` by whoever has the machine and the provider. The administrator looks once in 72 h.
def replace(keep_right_to_cancel):
    def nxt(s):
        wait, h, accepted, done = s                      # accepted: the real administrator
        if not wait and not done: yield 'attacker asks to replace', (1, 0, accepted, 0), None
        if accepted: yield 'provider takes the administrator out of the group', (wait, h, 0, done), None
        if wait and h < 72: yield '24 h', (wait, h + 24, accepted, done), None
        if wait and (accepted or keep_right_to_cancel): yield 'administrator cancels', (0, 0, accepted, 0), None
        if wait and h >= 72: yield 'replaced', (0, h, accepted, 1), None
    seen, found = explore((0, 0, 1, 0), nxt)
    if any(s[0] and not s[2] for s in seen) and not keep_right_to_cancel: found['nobody can cancel during the wait'] = ['provider takes the administrator out of the group']
    return seen, found

# 6. Whoever writes in the storage deletes the end of a mandate, or forges a checkpoint, after more seals.
def seals(names, checkpoint_trusted):
    # names: 'changed' since the last seal, 'alive' ones, or 'all' that exist
    # events of the mandate (1 active, 2 stopped) ; what the last seal says of it (0 nothing) ; forged
    def nxt(s):
        ev, says, sealed, forged = s                     # sealed: the highest event any seal has named
        if ev == 1 and sealed < 2: yield 'person stops the mandate', (2, says, sealed, forged), None
        inside = ev if names == 'all' or (names == 'alive' and ev == 1) or (names == 'changed' and ev != sealed) else 0
        if ev >= sealed: yield 'seal', (ev, inside, max(sealed, ev), forged), None
        if ev == 2 and sealed == 2: yield 'attacker deletes the stop', (1, says, sealed, forged), None
        if ev == 2 and not forged: yield 'attacker forges a checkpoint without the stop', (ev, says, sealed, 1), None
        cut = ev < sealed and says != 2                  # the last seal does not contradict what is there
        if cut or (forged and checkpoint_trusted): yield 'the mandate runs', s, 'runs after its stop, unnoticed'
    return explore((1, 0, 0, 0), nxt)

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
 ('recovery: the new key signs at once', lambda: recovery(0, 1), False),
 ('recovery: it waits, but what it signed stays', lambda: recovery(1, 0), False),
 ('recovery: it waits, and what it signed falls with it', lambda: recovery(1, 1), True),
 ('brake: read before each step, no pause in the acts', lambda: brake(0, 1), False),
 ('brake: a pause in the acts, but not read before each step', lambda: brake(1, 0), False),
 ('brake: both', lambda: brake(1, 1), True),
 ('replace: the provider can remove who cancels', lambda: replace(0), False),
 ('replace: who was accepted at the start can always cancel', lambda: replace(1), True),
 ('seals: name what changed', lambda: seals('changed', 0), False),
 ('seals: name what is alive', lambda: seals('alive', 0), False),
 ('seals: name all, but checkpoints are believed', lambda: seals('all', 1), False),
 ('seals: name all that exists, and no checkpoints there', lambda: seals('all', 0), True)]
wrong = 0
for name, f, safe in RUNS:
    seen, found = f(); wrong += (not found) != safe
    print(f'{name}: {len(seen)} states;', 'no violation' if not found else '')
    for k, v in found.items(): print('    ', k, ':', ' -> '.join(v) or '-')
print('EVERY RUN AS EXPECTED' if not wrong else f'{wrong} RUNS NOT AS EXPECTED')
