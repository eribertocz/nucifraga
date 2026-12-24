"""Writes spec/INDEX.md: each rule, its file and how it begins. With --check it writes nothing and fails if it is out of date. Run at the root."""
import re,glob,sys
rows={}
for f in sorted(glob.glob('spec/**/*.md',recursive=True)):
    if f.endswith('INDEX.md'): continue
    s=open(f).read()
    for r,x in re.findall(r'^## ([A-Z]{3}-\d+) (.*)',s,re.M): rows.setdefault(r,(f[5:],'**'+x+'**'))
    for r,x in re.findall(r'^(?:- |\| )?\*\*([A-Z]{3}-\d+(?:\.\d+)?)\.?(?:\*\*)?[ .|]*(.*)',s,re.M):
        x=re.sub(r'\*\*|`|\[([^\]]*)\]\([^)]*\)',r'\1',x).split('|')[0].strip(); cut=re.split(r'(?<=[.:;]) ',x)[0].rstrip('.:;')
        rows.setdefault(r,(f[5:],cut if len(cut)<=90 else cut[:87].rsplit(' ',1)[0]+'…'))
key=lambda r:(r.split('-')[0],[int(n) for n in r.split('-')[1].split('.')])
out='# Index of rules\n\nWritten by `tools/index.py`. Do not edit it by hand.\n\n| Rule | Begins | File |\n|---|---|---|\n'+''.join(f'| {r} | {rows[r][1]} | [`{rows[r][0]}`]({rows[r][0]}) |\n' for r in sorted(rows,key=key))
if '--check' in sys.argv: sys.exit(0 if open('spec/INDEX.md').read()==out else 'spec/INDEX.md is out of date: run tools/index.py')
open('spec/INDEX.md','w').write(out); print(len(rows),'rules in the index')
