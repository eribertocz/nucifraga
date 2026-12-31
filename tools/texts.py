"""Texts (TXT-1.4): both languages, three parts, the same words between braces, a text for each code of a version and no code unknown. Run at the root."""
import re,sys
t=open('spec/reference/texts.md').read(); known=set(re.findall(r'^\| `(NUC_[A-Z_]+)`',open('spec/reference/codes.md').read(),re.M))
bad=[]; parts={}; now=None; n=0
braces=lambda s:sorted(re.findall(r'\{[a-z_]+\}',s))
for line in t.splitlines():
    if not line.startswith('|') or '---' in line: continue
    c=[x.strip() for x in line.strip('|').split('|')]
    if len(c)==4 and c[1] in('happened','not_done','next'):
        if c[0]: now=c[0]; parts[now]=[]
        parts[now].append(c[1]); pair=c[2:]
    elif len(c)==3 and re.match(r'`[a-z.-]+`$',c[0]): now=c[0]; pair=c[1:]
    elif len(c)==4 and re.match(r'\d+\.\d+$',c[1]): now=c[0]; pair=c[2:]
    else: continue
    n+=1
    if not all(pair): bad.append(f'{now}: a language is missing')
    if braces(pair[0])!=braces(pair[1]): bad.append(f'{now}: braces differ')
    if max(map(len,pair))>300: bad.append(f'{now}: too long')
for k,v in parts.items():
    if v!=['happened','not_done','next']: bad.append(f'{k}: parts {v}')
    if re.match(r'`(\w+)`',k)[1] not in known: bad.append(f'{k}: unknown code')
for page in re.split(r'^\*\*From .*$',t,flags=re.M):   # a later version may write a text again
    seen=set(); [bad.append(f'{k}: twice') for k in re.findall(r'^\| (`[a-z.-]+`) \| [^|]+ \| [^|]+ \|$',page,re.M) if '.' in k and (k in seen or seen.add(k))]
have={re.match(r'`(\w+)`',k)[1] for k in parts}
done=('0.1','0.2'); plan=set(re.findall(r'NUC_[A-Z_]+',''.join(open(f'plans/{v}.md').read() for v in done)))
bad+=[f'{c}: named by the plan of a version, without text' for c in sorted(plan-have)]
rules=set(re.findall(r'[A-Z]{3}-\d+\.\d+',''.join(open(f'coverage/{v}.md').read() for v in done)))
import glob
for f in glob.glob('spec/**/*.md',recursive=True):
    if f.endswith('texts.md') or '/requests' in f: continue
    for r,b in re.findall(r'^- \*\*([A-Z]{3}-\d+\.\d+)\.\*\* (.*)$',open(f).read(),re.M):
        if r in rules: bad+=[f'{c}: named by {r}, without text' for c in set(re.findall(r'NUC_[A-Z_]+',b))-have]
keys=set(re.findall(r'^\| `([a-z_.0-9]+)` \| \d+\.\d+ \|',t[t.index('## TXT-4'):t.index('| Argument of a command')],re.M)); conf=open('spec/reference/configuration.md').read(); want=set()
for l in conf[conf.index('## CFG-2'):conf.index('## CFG-3')].splitlines():
    if l.startswith('| `'):
        first=''
        for k in re.findall(r'`([^`]+)`',l.split('|')[1]):
            k=k.replace('[]','').replace('.*','')
            if k.startswith('.'): k=first.rsplit('.',1)[0]+k
            else: first=k
            want.add(k)
bad+=[f'{k}: of CFG-2, without words in TXT-4' for k in sorted(want-keys)]+[f'{k}: in TXT-4 and not in CFG-2' for k in sorted(keys-want)]
print(n,'texts',len(have),'codes'); [print(b) for b in bad]; sys.exit(bool(bad))
