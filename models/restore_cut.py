"""STO-4.10 and STO-4.11: a restore on disk, cut after every single move or deletion, up to three times in a row, and then
a second one of another backup, cut too, before the service was ever ready. In the end there is one state, whole, and
`replaced` is always the first one; and `--undo`, cut too, always gives back the first one. Two wrong ways must fail, or the model proves nothing: deciding the step without
the index, and a second restore that throws `replaced` away."""
import itertools
KEEP = {'lock', 'copying', 'reserve', 'socket', 'lost+found', 'restoring', 'replaced'}
def steps(d, by_index):                              # d: name -> origin; d['restoring'], d['replaced']: dicts
    r = d['restoring']
    if 'complete' not in r: del d['restoring']; yield; return
    index = r['index']
    if not by_index or index <= set(r):              # (1)
        for n in sorted(set(d) - KEEP):
            x = d.pop(n)
            if r['complete'] == 'first': d.setdefault('replaced', {})[n] = x
            yield
    for n in sorted(set(r) & index): d[n] = r.pop(n); yield   # (2)
    del r['complete']; yield                         # (3)
    del d['restoring']; yield
def restore(d, backup, by_index, keep):
    if 'restoring' in d: yield from steps(d, by_index)
    if not keep and 'replaced' in d: del d['replaced']; yield
    d['restoring'] = {'index': set(backup)}; yield
    for n in sorted(backup): d['restoring'][n] = backup[n]; yield
    d['restoring']['complete'] = 'again' if 'replaced' in d else 'first'; yield
    yield from steps(d, by_index)
def undo(d, by_index):
    if 'restoring' in d: yield from steps(d, by_index)
    if 'replaced' not in d: return                   # it had already ended
    r = d['replaced']; r['index'] = set(r) - {'index', 'complete'}; r['complete'] = 'undo'; yield
    yield from start(d, by_index)
def start(d, by_index):
    if 'complete' in d.get('replaced', {}): d['restoring'] = d.pop('replaced'); yield
    if 'restoring' in d: yield from steps(d, by_index)
def run(g, cut):
    for i, _ in enumerate(g):
        if i == cut: return False
    return True
def explore(by_index=True, keep=True):
    n = bad = 0; names = ['blobs', 'format', 'installation', 'keys', 'streams']
    for lack in itertools.product((set(), {'blobs', 'streams'}), repeat=3):
        old, new, third = ({k: w for k in names if k not in l} for w, l in zip(('old', 'new', 'third'), lack))
        for a, b, c in itertools.product(range(20), range(-1, 14), range(-1, 34)):
            d = {'lock': 'L', 'lost+found': 'R', **old}; done = run(restore(d, new, by_index, keep), a)
            if b >= 0: run(start(d, by_index), b)
            last = c >= 0 and run(restore(d, third, by_index, keep), c)
            run(start(d, by_index), 10**6); top = {k: v for k, v in d.items() if k not in KEEP}; n += 1
            bad += (top not in (old, new, third) or (last and top != third) or (done and c < 0 and top != new)
                    or d['lock'] != 'L' or d['lost+found'] != 'R' or 'restoring' in d
                    or d.get('replaced', old) != old or (top != old and 'replaced' not in d))
    for a in itertools.product(range(-1, 20), range(-1, 20)):          # the order to undo, cut twice
        d = {'lock': 'L', 'lost+found': 'R', **{k: 'old' for k in names}}; run(restore(d, {k: 'new' for k in names}, by_index, keep), 10**6)
        for x in a:
            if x >= 0: run(undo(d, by_index), x); run(start(d, by_index), x // 2)
        run(undo(d, by_index), 10**6); n += 1
        bad += {k: v for k, v in d.items() if k not in KEEP} != {k: 'old' for k in names} or 'restoring' in d or 'replaced' in d
    return n, bad
good, no_index, no_keep = explore(), explore(by_index=False), explore(keep=False)
print('as the rules say: %d cuts, %d faults' % good)
print('without the index: %d cuts, %d faults' % no_index); print('throwing `replaced` away: %d cuts, %d faults' % no_keep)
assert good[1] == 0 and no_index[1] > 0 and no_keep[1] > 0
