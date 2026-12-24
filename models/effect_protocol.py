"""Exhaustive exploration of RUN-2/RUN-3: two replicas, one change, pauses and crashes anywhere.

Time is abstracted: a takeover may happen at any instant, which covers any pause or slow clock.
A sent call may reach the module at any later instant, or never.
"""
from collections import deque
import sys

# state: stream, replicas((alive, pc, view)), inflight(attempt count), effects, crashes left
def explore(guard, retry_when_unsure, attempts=2, crashes=2, fence=True):
    # guard: False; True (the module never forgets it); 'content' (the state comes back when the person undoes, RUN-3.9)
    init = ((), ((1, 'idle', 0), (1, 'idle', 0)), 0, 0, crashes, 0)
    seen, todo, worst, ends, stuck = {init: None}, deque([init]), 0, set(), 0
    bad = None
    def nxt(s):
        st, rs, fl, ef, cr, un = s
        if ef and not un: yield 'the person undoes', (st, rs, fl, ef, cr, 1)
        for a, n in step(st, rs, fl, ef, cr, un): yield a, n + (un,)
    def step(st, rs, fl, ef, cr, un):
        def rep(i, r): return tuple(r if j == i else x for j, x in enumerate(rs))
        def cas(view): return view == len(st) or not fence
        if fl:                                        # module receives or network loses
            applied = ef if guard and ef >= 1 and not (guard == 'content' and un) else ef + 1
            yield 'arrive', (st, rs, fl - 1, applied, cr)
            yield 'lost', (st, rs, fl - 1, ef, cr)
        for i, (al, pc, v) in enumerate(rs):
            if not al:
                yield f'restart{i}', (st, rep(i, (1, 'idle', 0)), fl, ef, cr); continue
            if cr: yield f'crash{i}', (st, rep(i, (0, 'idle', 0)), fl, ef, cr - 1)
            fin = st and st[-1] in ('done', 'unknown')
            if pc == 'idle' and not fin and st.count('T') < 4:   # takeover
                yield f'take{i}', (st + ('T',), rep(i, (1, 'own', len(st) + 1)), fl, ef, cr)
            if pc == 'own' and v == len(st) and not fin:
                seenst = [e for e in st if e != 'T']
                if not seenst or seenst[-1] == 'none':
                    if seenst.count('intent') < attempts:
                        yield f'intent{i}', (st + ('intent',), rep(i, (1, 'send', len(st) + 1)), fl, ef, cr)
                elif seenst[-1] == 'intent':          # someone else's intent: ask the module
                    if ef: out = 'done'
                    else: out = 'none' if retry_when_unsure else 'unknown'
                    yield f'resolve{i}', (st + (out,), rep(i, (1, 'own', len(st) + 1)), fl, ef, cr)
            if pc == 'send':                          # may be stale: a pause fits here
                yield f'send{i}', (st, rep(i, (1, 'wait', v)), fl + 1, ef, cr)
            if pc == 'wait' and ef:
                if cas(v): yield f'ok{i}', (st + ('done',), rep(i, (1, 'idle', 0)), fl, ef, cr)
                else: yield f'stale{i}', (st, rep(i, (1, 'idle', 0)), fl, ef, cr)
            if pc in ('own', 'wait'): yield f'drop{i}', (st, rep(i, (1, 'idle', 0)), fl, ef, cr)
    while todo:
        s = todo.popleft()
        if s[3] > worst:
            worst = s[3]
            if worst == 2: bad = s
        if s[0] and s[0][-1] in ('done', 'unknown'): ends.add((s[0][-1], s[3]))
        for a, n in nxt(s):
            if n not in seen: seen[n] = (s, a); todo.append(n)
    trace = []
    while bad and seen[bad]: bad, a = seen[bad]; trace.append(a)
    return len(seen), worst, sorted(ends), trace[::-1]

for name, g, r in (('A first draft: ask, then try again', False, True),
                   ('B ask; when unsure, stop and tell a person', False, False),
                   ('C key, or a state that never comes back, checked by the module, then try again', True, True),
                   ('D a state that comes back when the person undoes', 'content', True)):
    n, w, e, t = explore(g, r)
    print(f'{name}\n  states {n}; most effects of one change: {w}; ends {e}')
    if t: print('  shortest failure:', ' -> '.join(t))
