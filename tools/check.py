"""Rules defined twice or cited and not defined. Run inside spec/. Those of other modules appear as undefined."""
import re,glob,os,sys
# rules of other modules that share a prefix with ours, named outside spec/requests/
THEIRS={'CON-20.10','CON-21.2','CON-22.9','PRI-24','PRI-25','REQ-0604.2','REQ-0605','REQ-1063','REQ-1104','REQ-1225'}
t={f:open(f).read() for f in glob.glob('**/*.md',recursive=True)}; d={}
for f,s in t.items():
    for r in re.findall(r'^(?:\| )?(?:- )?\*\*([A-Z]{3}-\d+(?:\.\d+)?)',s,re.M)+re.findall(r'^## ([A-Z]{3}-\d+)',s,re.M): d.setdefault(r,[]).append(f)
have={k.split('-')[0] for k in d}
dup={k:v for k,v in d.items() if len(v)>1}
und=sorted({(r,f) for f,s in t.items() if 'parity' not in f and not f.startswith('requests') and f!='INDEX.md' for r in re.findall(r'\b[A-Z]{3}-\d+(?:\.\d+)?',s) if r.split('-')[0] in have and r not in d and r not in THEIRS})
if dup: print('defined twice:',dup)
if und: print('named and not defined:',und)
print(len(d),'rules',len(t),'files'); sys.exit(bool(dup or und))
