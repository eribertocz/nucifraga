"""Every schema is valid, accepts its valid examples and refuses each invalid one. Needs `jsonschema`. Run at the root."""
import glob, json, os, sys
from jsonschema import Draft202012Validator as V
bad = n = 0
for f in sorted(glob.glob('contracts/schemas/*.json')):
    s = json.load(open(f)); V.check_schema(s); name = os.path.basename(f)[:-len('.schema.json')]
    for w in ('valid', 'invalid'):
        files = [e for e in glob.glob(f'contracts/examples/{name}/{w}/*.json') if not e.endswith('.expected.json')]
        if not files: print('no', w, 'example of', name); bad = 1
        for e in files:
            n += 1
            found = {(''.join(f'/{p}' for p in x.absolute_path), x.validator) for x in V(s).iter_errors(json.load(open(e)))}
            if bool(found) == (w == 'valid'): print('wrong:', e, found); bad = 1
            if w == 'invalid':
                x = json.load(open(e[:-5] + '.expected.json'))
                if (x['at'], x['keyword']) not in found: print('another error:', e, found); bad = 1
    def bounds(x, at):
        global bad
        if isinstance(x, dict):
            if (x.get('type') == 'string' and not {'maxLength', 'enum'} & set(x)) or (x.get('type') == 'array' and 'maxItems' not in x): print('no maximum (CON-1.5):', name, at); bad = 1
            for k, v in x.items(): bounds(v, f'{at}/{k}')
        elif isinstance(x, list): [bounds(v, f'{at}/{i}') for i, v in enumerate(x)]
    bounds(s, '')
print(n, 'examples'); sys.exit(bad)
