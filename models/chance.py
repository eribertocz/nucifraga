"""Simulation for INV-4 and CAL: does looking everywhere invent causes? Do corrections stop it, and
do they still find a real one? Also: Shapley split adds up exactly; past-error intervals cover."""
import random, math
from itertools import permutations
from fractions import Fraction as F
rnd = random.Random(7); N = 200; RUNS = 2000
phi = lambda z: math.erfc(abs(z) / math.sqrt(2))
def bh(p, q=.05):
    s = sorted(range(len(p)), key=p.__getitem__); k = 0
    for i, j in enumerate(s, 1):
        if p[j] <= q * i / len(p): k = i
    return set(s[:k])
def trial(effect):
    z = [rnd.gauss(0, 1) for _ in range(N)]; z[0] += effect
    p = [phi(x) for x in z]
    return {i for i in range(N) if p[i] < .05}, bh(p)
a = [trial(0) for _ in range(RUNS)]
print('noise only, 200 places: invents a cause  without rule %.1f%%  with rule %.1f%%' % (100*sum(bool(x) for x, _ in a)/RUNS, 100*sum(bool(y) for _, y in a)/RUNS))
for e in (3, 4, 5):
    b = [trial(e) for _ in range(RUNS)]
    print(f'real cause of size {e}: found with rule %.1f%%' % (100*sum(0 in y for _, y in b)/RUNS))
def split(f, old, new):
    n = len(old); out = [F(0)]*n; ps = list(permutations(range(n)))
    for p in ps:
        cur = list(old)
        for i in p:
            x = f(cur); cur[i] = new[i]; out[i] += f(cur) - x
    return [o/len(ps) for o in out]
ok = 0
for _ in range(2000):
    o, w = ([F(rnd.randint(1, 9999), rnd.randint(1, 99)) for _ in range(3)] for _ in 'ab')
    f = lambda v: v[0]*v[1]*v[2]; ok += sum(split(f, o, w)) == f(w) - f(o)
print(f'exact splits: {ok}/2000')
def cover(walk):
    hit = 0
    for _ in range(RUNS):
        e = [abs(rnd.gauss(0, 1)) * (1 if not walk else 1 + i/60) for i in range(61)]
        past, last = sorted(e[:60]), e[60]; hit += last <= past[min(59, math.ceil(.9*61)-1)]
    return 100*hit/RUNS
print('90%% interval from past errors: stable series %.1f%%; series growing more erratic %.1f%%' % (cover(False), cover(True)))
