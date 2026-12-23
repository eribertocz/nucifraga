"""Rules defined twice or cited and not defined. Run inside spec/. Those of other modules appear as undefined."""
import re,glob,os
t={f:open(f).read() for f in glob.glob('**/*.md',recursive=True)}; d={}
for f,s in t.items():
    for r in re.findall(r'^(?:\| )?(?:- )?\*\*([A-Z]{3}-\d+(?:\.\d+)?)',s,re.M)+re.findall(r'^## ([A-Z]{3}-\d+)',s,re.M): d.setdefault(r,[]).append(f)
have={k.split('-')[0] for k in d}
print('dup',{k:v for k,v in d.items() if len(v)>1})
print('undef',sorted({(r,f) for f,s in t.items() if 'parity' not in f for r in re.findall(r'\b[A-Z]{3}-\d+(?:\.\d+)?',s) if r.split('-')[0] in have and r not in d}))
print(len(d),'rules',len(t),'files')
