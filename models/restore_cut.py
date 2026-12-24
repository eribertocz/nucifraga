"""STO-4.10 and STO-4.11: a restore on disk, cut after every single move or deletion, up to three times in a row.
In the end there is the state of before or that of the backup, whole. The run that decides the step without the
index must fail, or the model proves nothing."""
import itertools
KEEP = {'lock', 'copying', 'reserve', 'socket', 'lost+found', 'restoring', 'replaced'}
class Cut(Exception): pass
def steps(d, index, by_index):                       # d: name -> origin at the top; d['restoring'], d['replaced']: dicts
    r = d['restoring']
    if 'complete' not in r: del d['restoring']; yield; return
    if not by_index or index <= set(r):              # (1)
        for n in sorted(set(d) - KEEP): d.setdefault('replaced', {})[n] = d.pop(n); yield
    for n in sorted(set(r) & index): d[n] = r.pop(n); yield   # (2)
    del r['complete']; yield                         # (3)
    del d['restoring']; yield
def restore(d, backup):
    if 'restoring' in d: yield from steps(d, d['restoring'].get('index', set()), restore.by_index)
    if 'replaced' in d: del d['replaced']; yield
    d['restoring'] = {'index': set(backup)}; yield
    for n in sorted(backup): d['restoring'][n] = backup[n]; yield
    d['restoring']['complete'] = 1; yield
    yield from steps(d, set(backup), restore.by_index)
def start(d):
    if 'restoring' in d: yield from steps(d, d['restoring'].get('index', set()), restore.by_index)
def run(g, cut):
    for i, _ in enumerate(g):
        if i == cut: return False
    return True
def explore(by_index):
    restore.by_index = by_index; n = bad = 0
    names = ['blobs', 'format', 'installation', 'keys', 'streams']
    for lack_old, lack_new in itertools.product((set(), {'blobs', 'streams'}), repeat=2):
        old = {k: 'old' for k in names if k not in lack_old}; new = {k: 'new' for k in names if k not in lack_new}
        for a, b, c in itertools.product(range(20), range(-1, 14), range(-1, 8)):
            d = {'lock': 'L', 'lost+found': 'R', **old}; done = run(restore(d, new), a)
            for x in (b, c):
                if x >= 0: run(start(d), x)
            run(start(d), 10**6); top = {k: v for k, v in d.items() if k not in KEEP}; n += 1
            if top not in (old, new) or (done and top != new) or d['lock'] != 'L' or d.get('lost+found') != 'R' or 'restoring' in d: bad += 1
    return n, bad
good, wrong = explore(True), explore(False)
print('by the index: %d cuts, %d mixtures' % good); print('repeating the steps: %d cuts, %d mixtures' % wrong)
assert good[1] == 0 and wrong[1] > 0
