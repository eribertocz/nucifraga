"""Two protocols between replicas, every order explored. Run: python3 pack_and_renewal.py
1. FMT-3.8: a replica that slept writes on a name that packing has just freed.
2. IDN-3.7: two replicas renew the same token, one may stop or be slow at any instant."""
from collections import deque
def explore(start, steps, bad):
    seen, todo = {start: None}, deque([start])
    while todo:
        s = todo.popleft()
        if bad(s):
            path = []
            while seen[s]: s, a = seen[s]; path.append(a)
            return 'VIOLATION: ' + ', '.join(path[::-1])
        for a, n in steps(s):
            if n not in seen: seen[n] = (s, a); todo.append(n)
    return f'no violation in {len(seen)} states'

def pack(look_after, pack_first, first_pack=True):
    N = 3                                                                # batches 1..3, the last one final
    # state: batches present, those of the sleeper, is there a pack, sleeper (its next number, step), what a reader took as the stream
    def steps(s):
        here, mine, packed, (k, at), read = s
        if not packed and (first_pack or not here): yield 'pack written', (here, mine, True, (k, at), read)
        if packed or not first_pack:
            for b in here: yield f'batch {b} deleted', (here - {b}, mine, packed, (k, at), read)
        if at == 'asleep':
            if k in here: yield 'its write is refused', (here, mine, packed, (k, 'left'), read)
            else: yield f'writes batch {k}', (here, mine | {k}, packed, (k, 'wrote'), read)
        if at == 'wrote':
            yield 'stops', (here, mine, packed, (k, 'left'), read)
            if not look_after: yield 'acts', (here, mine, packed, (k, 'ACTS'), read)
            elif packed: yield 'sees the pack, deletes, leaves', (here, mine - {k}, packed, (k, 'left'), read)
            else: yield 'acts', (here, mine, packed, (k, 'ACTS'), read)
        if read is None:
            if pack_first and packed: r = 'whole'
            elif 1 in mine: r = 'FALSE'
            elif here >= {1, 2, 3}: r = 'whole'
            else: r = 'whole' if packed else 'LOST'
            yield 'somebody reads', (here, mine, packed, (k, at), r)
    out = [explore((frozenset({1, 2, 3}), frozenset(), False, (k, 'asleep'), None), steps, lambda s: s[3][1] == 'ACTS' or s[4] in ('FALSE', 'LOST')) for k in range(1, N + 1)]
    return next((o for o in out if o[0] == 'V'), out[0])
print('pack as FMT-3.8                      :', pack(True, True))
print('  without looking after writing      :', pack(False, True))
print('  reading the batches before the pack:', pack(True, False))
print('  deleting before the pack is written:', pack(True, True, False))

def renew(claim, tell_apart):
    # state: token the provider accepts (0 = grant dead), token written, events 'renewing' written, was the person removed, did one fail or wait too long, replicas, what was concluded
    def steps(s):
        prov, kept, claims, removed, trouble, reps, end = s
        if end: return
        if not removed: yield 'the person is removed', (0, kept, claims, True, trouble, reps, end)
        for i in (0, 1):
            step, tok, unsure = reps[i]
            put = lambda *r: reps[:i] + (r,) + reps[i + 1:]
            if step == 'idle' and kept < 3:
                if not claim: yield f'{i} reads', (prov, kept, claims, removed, trouble, put('call', kept, False), end)
                else:
                    n = claims.count(kept)
                    if n == 0: yield f'{i} writes renewing', (prov, kept, claims + (kept,), removed, trouble, put('call', kept, False), end)
                    elif n == 1: yield f'{i} waited 30 s, writes renewing', (prov, kept, claims + (kept,), removed, True, put('call', kept, True), end)
            if step == 'call':
                yield f'{i} stops', (prov, kept, claims, removed, True, put('gone', 0, False), end)
                if prov == tok: yield f'{i} renews', (tok + 1, kept, claims, removed, trouble, put('write', tok + 1, unsure), end)
                else: yield f'{i} is refused', (0, kept, claims, removed, trouble, put('gone', 0, False), 'ask again' if tell_apart and claims.count(tok) > 1 else 'REMOVED')
            if step == 'write':
                yield f'{i} stops', (prov, kept, claims, removed, True, put('gone', 0, False), end)
                yield f'{i} writes the token', (prov, max(kept, tok), claims, removed, trouble, put('idle', 0, False), end)
    bad = lambda s: (s[6] == 'REMOVED' and not s[3]) or (s[0] == 0 and not s[3] and not s[4])
    return explore((1, 1, (), False, False, (('idle', 0, False),) * 2, None), steps, bad)
print('renewal as IDN-3.7                   :', renew(True, True))
print('  each one renews by itself          :', renew(False, True))
print('  every refusal means removed        :', renew(True, False))
