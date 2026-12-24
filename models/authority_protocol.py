"""Exhaustive exploration of APR/MND: one proposal or one mandate, two replicas, a person who
cancels, an administrator who revokes or brakes, and somebody else who edits the target."""
from collections import deque

def run(init, nxt, bad):
    seen, todo, found = {init: None}, deque([init]), {}
    while todo:
        s = todo.popleft()
        for b in bad(s):
            if b not in found:
                tr, x = [], s
                while seen[x]: x, a = seen[x]; tr.append(a)
                found[b] = tr[::-1]
        for a, n in nxt(s):
            if n not in seen: seen[n] = (s, a); todo.append(n)
    return len(seen), found

# ---- proposal: (phase, target, perm, brake, r0, r1, inflight, effects, flags)
# phase: open approved started cancelled ; replica: idle checked ; flags: violations seen at the effect
def proposal(reserve, module_checks):
    init = ('open', 0, 1, 0, 'idle', 'idle', 0, 0, frozenset())
    def nxt(s):
        ph, tg, pm, br, r0, r1, fl, ef, vi = s
        rs = (r0, r1)
        if ph == 'open': yield 'approve', ('approved',) + s[1:]
        if ph == 'approved' or (not reserve and ph == 'started'):
            yield 'cancel', ('cancelled',) + s[1:]
        if tg == 0: yield 'other_edits', (ph, 1) + s[2:]
        if pm: yield 'revoke', (ph, tg, 0) + s[3:]
        if not br: yield 'brake', (ph, tg, pm, 1) + s[4:]
        for i in (0, 1):
            def rep(v): return tuple(v if j == i else rs[j] for j in (0, 1))
            if rs[i] == 'idle' and ph == 'approved' and tg == 0 and pm and not br:
                yield f'check{i}', (ph, tg, pm, br, *rep('checked'), fl, ef, vi)
            if rs[i] == 'checked':
                if reserve:                      # "started" is an event of the proposal's stream
                    if ph == 'approved' and not br:
                        yield f'start{i}', ('started', tg, pm, br, *rep('done'), fl + 1, ef, vi)
                    yield f'refused{i}', (ph, tg, pm, br, *rep('idle'), fl, ef, vi) if ph == 'approved' else (ph, tg, pm, br, *rep('done'), fl, ef, vi)
                else:
                    yield f'send{i}', ('started' if ph == 'approved' else ph, tg, pm, br, *rep('done'), fl + 1, ef, vi)
        if fl:
            yield 'lost', (ph, tg, pm, br, r0, r1, fl - 1, ef, vi)
            if module_checks and (tg != 0 or not pm or ef):
                yield 'module_refuses', (ph, tg, pm, br, r0, r1, fl - 1, ef, vi)
            else:
                v = set(vi)
                if ph == 'cancelled': v.add('ran after a confirmed cancel')
                if tg != 0: v.add('overwrote the work of another person')
                if not pm: v.add('ran without permission')
                if ef: v.add('ran twice')
                yield 'effect', (ph, tg, pm, br, r0, r1, fl - 1, min(ef + 1, 2), frozenset(v))
    return run(init, nxt, lambda s: s[8])

# ---- mandate with limit 2: (events reserved, replicas(view), effects)
def mandate(reserve, limit=2):
    init = (0, ('idle', 'idle'), 0)
    def nxt(s):
        used, rs, ef = s
        for i in (0, 1):
            def rep(v): return tuple(v if j == i else rs[j] for j in (0, 1))
            if rs[i] == 'idle' and used < limit: yield f'read{i}', (used, rep(used), ef)
            if isinstance(rs[i], int):
                if reserve:
                    if rs[i] == used: yield f'reserve{i}', (used + 1, rep('go'), ef)
                    else: yield f'taken{i}', (used, rep('idle'), ef)
                else: yield f'run{i}', (used + 1, rep('idle'), min(ef + 1, 9))
            if rs[i] == 'go': yield f'run{i}', (used, rep('idle'), min(ef + 1, 9))
    return run(init, nxt, lambda s: ['more uses than granted'] if s[2] > limit else [])

for n, f in (('proposal, checks only before sending', lambda: proposal(False, False)),
             ('proposal, start reserved in the stream', lambda: proposal(True, False)),
             ('proposal, start reserved and module checks state, permission and repetition', lambda: proposal(True, True)),
             ('mandate, count then run', lambda: mandate(False)),
             ('mandate, use reserved before running', lambda: mandate(True))):
    c, found = f()
    print(f'{n}\n  states {c}; ' + ('no violation' if not found else ''))
    for k, v in found.items(): print('  VIOLATION', k, ':', ' -> '.join(v))
