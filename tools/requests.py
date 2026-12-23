"""Checks the requests to other modules and writes their index in spec/requests.md. Run at the root.
`--issue REQ-4.7` prints the title and body of one, exactly as it would be opened."""
import re, sys, glob
M=('ornis','accipiter','ceyx','mergus','menura'); q={}
for m in M:
    t=open(f'spec/requests/{m}.md').read()
    for b in re.split(r'^### ',t,flags=re.M)[1:]:
        h,body=b.split('\n',1); i,title=h.split(' ',1); assert i not in q,i
        for w in ('**Kind**','**Needed for**','**Touches**','**Problem.**','**Proposal.**','**Accepted when**','**Without it.**'): assert w in body,(i,w)
        g=lambda k:re.search(r'\*\*'+k+r'\*\* (.*?)(?= · \*\*|$)',body,re.M)
        q[i]=dict(m=m,title=title,body=body.strip(),kind=g('Kind')[1],need=g('Needed for')[1],after=g('After')[1] if g('After') else '')
for i,r in q.items():
    for x in re.findall(r'REQ-[1-5]\.\d+',r['body']): assert x in q,(i,x)
if '--issue' in sys.argv:
    r=q[sys.argv[-1]]; print(f"{r['m']}: {r['title']}\n\n{r['body']}\n\nRequested by Nucifraga ({sys.argv[-1]}). It is a proposal: this module decides."); sys.exit()
o=[]
for m in M:
    o+=[f'### {m.capitalize()} ({sum(r["m"]==m for r in q.values())})','','| # | Request | Kind | Needed for | After |','|---|---|---|---|---|']
    o+=[f"| **{i}** | {r['title']} | {r['kind']} | {r['need'].replace('**','')} | {r['after'] or '—'} |" for i,r in q.items() if r['m']==m]+['']
t=open('spec/requests.md').read(); a,b='<!-- index -->\n','<!-- end of index -->'
i,j=t.index(a)+len(a),t.index(b); open('spec/requests.md','w').write(t[:i]+'\n'+'\n'.join(o)+'\n'+t[j:]); print(len(q),'requests')
