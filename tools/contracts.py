"""Every schema is valid, accepts its valid examples and refuses each invalid one. Needs `jsonschema`. Run at the root."""
import glob, json, os, sys
from jsonschema import Draft202012Validator as V
bad = n = 0
for f in sorted(glob.glob('contracts/schemas/*.json')):
    s = json.load(open(f)); V.check_schema(s); name = os.path.basename(f)[:-len('.schema.json')]
    for w in ('valid', 'invalid'):
        files = glob.glob(f'contracts/examples/{name}/{w}/*.json')
        if not files: print('no', w, 'example of', name); bad = 1
        for e in files:
            n += 1
            if V(s).is_valid(json.load(open(e))) != (w == 'valid'): print('wrong:', e); bad = 1
print(n, 'examples'); sys.exit(bad)
