"""Says in which version each rule enters (RDM-3) and writes `coverage/<version>.md`. Run at the root.
`coverage/assignment.json` names rules, chapters (`STO-3`) or prefixes (`STO`); the most precise one wins.
`--check` writes nothing, and fails if a list is not up to date. A plan must have each rule of its version once."""
import re, sys, json, glob
A = json.load(open('coverage/assignment.json')); by = {}
for v, names in A.items():
    for n in names: assert n not in by, ('assigned twice', n); by[n] = v
rules, text = {}, {}
for f in sorted(glob.glob('spec/**/*.md', recursive=True)):
    if '/requests' in f or '/decisions' in f: continue
    s = open(f).read()
    for r, body in re.findall(r'^- \*\*([A-Z]{3}-\d+\.\d+)\.\*\* (.*)$', s, re.M): assert r not in rules, ('twice', r); rules[r] = f
    text[f] = s
def version(r):
    for n in (r, r.split('.')[0], r.split('-')[0]):
        if n in by: used.add(n); return by[n]
    sys.exit(f'{r} is in no version')
used = set(); out = {}
for r, f in rules.items(): out.setdefault(version(r), {}).setdefault(f, []).append(r)
have = set(rules) | {r.split('.')[0] for r in rules} | {r.split('-')[0] for r in rules} | {'VIS', 'PRI', 'REQ', 'THR-1', 'THR-3'}
assert not (x := set(by) - have), ('names nothing', x)
assert not (x := set(by) - used - {'VIS', 'PRI', 'REQ', 'THR-1', 'THR-3'}), ('never used', x)
cases = {r for f, s in text.items() for l in re.findall(r'^\| \d+ \|.*$', s, re.M) for r in re.findall(r'[A-Z]{3}-\d+\.\d+', l.rsplit('|', 2)[1])}
bad = 0; order = [v for v in A if v != 'none']; total = 0
for v in order:
    n = sum(map(len, out[v].values())); total += n
    t = ['<!-- Written by tools/coverage.py. Not edited by hand. -->', '', f'# Rules of {v}', '',
         f'{n} rules enter in this version (RDM-3.1). Those in **bold** already have a test case in their file; the others receive theirs in the plan of the version.', '', '| File | Rules |', '|---|---|']
    t += [f"| [`{f[5:]}`](../{f}) | {', '.join('**%s**' % r if r in cases else r for r in rs)} |" for f, rs in out[v].items()]
    t = '\n'.join(t) + '\n'; p = f'coverage/{v}.md'
    if '--check' in sys.argv:
        try: ok = open(p).read() == t
        except OSError: ok = False
        if not ok: print('not up to date:', p); bad = 1
    else: open(p, 'w').write(t)
for p in glob.glob('plans/*.md'):
    v = p[6:-3]; named = re.findall(r'^\| ([A-Z]{3}-\d+\.\d+) \|', open(p).read(), re.M); want = {r for rs in out[v].values() for r in rs}
    if sorted(named) != sorted(want): bad = 1; print(p, 'missing', sorted(want - set(named)), 'not of it', sorted(set(named) - want), 'twice', sorted({r for r in named if named.count(r) > 1}))
print(' '.join(f'{v}:{sum(map(len, out[v].values()))}' for v in order)); print(total, 'rules in', len(order), 'versions; outside:', sum(map(len, out.get('none', {}).values())))
sys.exit(bad)
