"""Builds reference/parity-ledger.md from the siblings' own files and fails if a function has no row."""
import os, re, sys, glob, collections
# folder that holds the clones of the five modules
B=os.environ.get('ORNIS_REPOS','..').rstrip('/')+'/'; OUT=sys.argv[1]
rd=lambda p: open(B+p).read()
REL={'accipiter':(0,5,1),'ceyx':(0,3,0),'mergus':(0,8,0),'menura':(1,6,2),'ornis':(0,2,1)}
v=lambda s: tuple(int(x) for x in s.split('.')) if s and s[0].isdigit() else (99,)
rows=[]; missing=[]
def add(m,f,since,rule):
    for pat,lev,way,frm in rule:
        if re.search(pat,f): 
            fr=max(filter(None,(since,frm)),key=v,default=''); rows.append((m,f,lev,way,fr)); return
    missing.append((m,f))
# ---- Accipiter: every route
t=rd('accipiter/spec/doors/api/openapi.yaml').split('\n'); p=verb=summ=None
A=[(r'/v1/audit/(search|verify|export)|admin/repeat|GET /v1/admin','observe','direct',None),
   (r'(approve|activate|withdraw|rollback)`|admin/keys','reserved','guide',None),(r'rehearse','prepare','direct',None),(r'/v1/admin|/v1/audit(?!/mine)','change','direct',None),
   (r'healthz|readyz|openapi|well-known|capabilities','observe','direct',None),
   (r'warm','change','guide',None),(r'export','observe','direct',None),(r'.','observe','direct',None)]
for l in t:
    if m:=re.match(r'^  (/\S+):',l): p=m[1]
    if m:=re.match(r'^    (get|post|put|delete|patch):',l): verb=m[1]
    if m:=re.match(r'^      summary: (.*)',l): summ=m[1]
    if (m:=re.match(r'^      x-accipiter-since: "?([\d.]+)',l)):
        since={'0.8.0':'0.7.0','0.7.0':'0.8.0'}.get(m[1],m[1])  # its labels are swapped; decision 0115 corrects it
        f=f'{summ} (`{verb.upper()} {p}`)'; add('accipiter',f,since,A)
# ---- Ceyx: routes, acts, edit operations, links, administration
h=rd('ceyx/spec/contracts/http.md'); lib=rd('ceyx/spec/contracts/library-and-access.md'); ed=rd('ceyx/spec/contracts/edit.md')
s=h[h.index('**CON-27.1.**'):h.index('**CON-27.2.**')]
C=[(r'/links','reserved','handoff',None),(r'/host/','observe','direct','0.17.0'),(r'PATCH /me|/me/sessions','change','handoff',None),
   (r'/activity','observe','direct','0.15.0'),(r'/views','prepare','direct','0.15.0'),(r'/images`|/intents|/check','prepare','direct','0.15.0'),
   (r'.','observe','direct','0.15.0')]
for l in s.split('\n'):
    if re.match(r'^\| `(GET|POST|PATCH|DELETE)',l):
        c=[x.strip() for x in l.split('|')]; f=c[1]; since=(re.search(r'\d+\.\d+\.\d+',c[5]) or [''])[0]
        if re.search(r'/acts`$|POST /entries`$|/edits|/admin/…|/model/…|POST /folders`',f) and '/links' not in f and '/views' not in f: continue
        if '/host/' in f: continue                          # plumbing between Ceyx and a piece, not a person's function
        if '`GET /activity`' in f:
            rows.append(('ceyx','One\'s own activity (`GET /activity`)','observe','direct','0.15.0')); rows.append(('ceyx','Activity of other people (`GET /activity`)','observe','handoff','0.3.0')); continue
        add('ceyx',re.sub(r' \(`(parent|folder|person)`.*?\)','',f),since,C)
def acts(a,b): return re.findall(r'^\| ((?:`\w+`(?:, )?)+)',lib[lib.index(a):lib.index(b)],re.M)
def names(xs): return [n for x in xs for n in re.findall(r'`(\w+)`',x)]
for n in names(acts('**CON-16.11.**','**CON-16.12.**')): add('ceyx','Create: `'+n+'`','0.10.0',[(r'save_library','change','direct','0.15.0'),(r'.','prepare','direct','0.15.0')])
for n in names(acts('**CON-16.12.**','**CON-16.13.**')): add('ceyx','Entry: `'+n+'`','0.5.0' if n in ('publish','restore','download') else '0.3.0',[(r'download','observe','direct','0.15.0'),(r'.','change','handoff',None)])
for n in names(acts('**CON-17.10.**','## CON-18')): add('ceyx','Folder: `'+n+'`','0.3.0',[(r'grants|reassign','reserved','handoff',None),(r'.','change','handoff',None)])
for n in ('create_link','change_link','renew_link','revoke_link','move_link_version'):
    assert n in lib; add('ceyx','Link: `'+n+'`','0.16.0',[(r'.','reserved','handoff',None)])
i=ed.index('| Family | `do`'); blk=ed[i:ed.index('**CON-5.14.**')]
for l in blk.split('\n'):
    c=l.split('|')
    if len(c)>3 and '`' in c[2]:
        for n in re.findall(r'`(\w+)`',c[2]):
            if n!='do': add('ceyx','Edit: `'+n+'`','0.10.0',[(r'accept_finding|withdraw','change','direct','0.15.0'),(r'.','prepare','direct','0.15.0')])
for f in glob.glob(B+'ceyx/spec/contracts/*.md'):
    x=open(f).read()
    for l in x.split('\n'):
        m=re.match(r'^\| (`(GET|POST|DELETE) /admin/[^|]*)\|',l)
        if m and '…' not in l and not f.endswith('library-requests.md'): add('ceyx','Administration: '+m[1].strip(),(re.search(r'\d+\.\d+\.\d+',l) or ['0.3.0'])[0],[(r'^Administration: `GET','observe','handoff',None),(r'verify','observe','handoff',None),(r'.','reserved','handoff',None)])
        m=re.match(r'^\| (`(GET|POST) /model/[a-z]+`)',l)
        if m: add('ceyx','Model: '+m[1],'0.10.0',[(r'.','observe','direct','0.15.0')])
# ---- Mergus: the command map
cm=rd('mergus/spec/cli/commands.md'); fam=cm[cm.index('| Family'):cm.index('### MG-REQ-1301')]
cmds=[]
for l in fam.split('\n')[2:]:
    c=l.split('|')
    if len(c)>3: cmds+=re.findall(r'`([^`]+)`',c[2])
cmds+=['new model' if 'new model' not in cmds else None,'profile','describe','review','secret set','secret rotate','schedule pause','schedule resume','run status','schedule status','backup verify','backup runbook']
cmds=[c for c in dict.fromkeys(filter(None,cmds))]
DOC='documents'
M=[(r'^(python)$','change','guide','0.9.0'),(r'^ui$','observe','guide','0.10.0'),(r'^completions$','observe','guide','0.13.0'),(r'^forget$','reserved','guide','1.1.0'),(r'^init$','prepare','guide','0.8.0'),(r'^(run|schedule) status$','observe','direct','1.4.0'),(r'^(lineage|audit|why)$','observe','direct','1.4.0'),
   (r'^(status|why|lineage|audit|ls)$','observe','direct','1.4.0'),(r'^(plan|explain|preview|diff|describe|profile|review|validate|config|suggest|source test|doctor|audit verify|docs|schema|explain <code>)$','observe','direct','1.4.0'),
   (r'^(new model|add source|mv|fmt|contract lock|macro|preset|dev|source record|init|extension)$','prepare','direct','1.4.0'),
   (r'^restore-table$','reserved','guide','1.4.0'),(r'^(run|backfill|promote|rollback|schedule.*)$','change','direct','1.4.0'),
   (r'^(restore|secret rotate)$','reserved','guide','0.12.0'),(r'^(forget|secret.*)$','reserved','guide','0.8.0'),(r'^(ui|completions)$','observe','guide','0.8.0'),(r'^bug-report$','prepare','guide','0.12.0'),(r'^migrate$','change','guide','0.9.0'),(r'^backup (verify|runbook)$','observe','guide','0.9.0'),(r'^(backup|upgrade|self update)$','change','guide','0.12.0')]
for c in cmds:
    add('mergus',c,'0',M)
rows=[(m,('`mergus '+f+'`') if m=='mergus' else f,l,w,s) for m,f,l,w,s in rows]
missing=[x for x in missing]
# ---- Menura: commands
me=sorted(set(re.findall(r'`menura ([a-z-]+)',''.join(open(f).read() for f in glob.glob(B+'menura/spec/**/*.md',recursive=True)+[B+'menura/README.md'])))-{'--version','--help'})
for c in me: add('menura','`menura '+c+'`','1.6.2',[(r'migrate','prepare','direct',None),(r'.','observe','direct',None)])
# ---- Ornis: no list a program can read; by hand from its rules
for f,l,w in (('See the state and versions (ADM-2)','observe','guide'),('People and roles (ACS, IDP-5.2)','reserved','guide'),('Upgrade (UPG-1)','change','guide'),('Back up now, restore test (BKP-1, BKP-3)','change','guide'),('Restore or move (BKP-5)','reserved','guide'),('Pause (ADM-3)','change','guide'),('Rescue (ADM-5)','reserved','guide'),('Record of `ornis` (ADM-6)','observe','guide'),('Change provider or address (IDP-6, NET-1)','reserved','guide'),('Growth assistant (GRW-1)','reserved','guide'),('Uninstall (ADM-8)','reserved','guide'),('Certificates (ADM-2.2)','change','guide'),('Rotate keys (ADM-2.2)','reserved','guide'),('Outside copy of the seals (ADM-2.2)','change','guide'),('Diagnostic report (ADM-2.2)','prepare','guide')):
    rows.append(('ornis',f,l,w,'?'))
print('without a row:',missing or 'none')
rows=list(dict.fromkeys(rows)); cnt=collections.defaultdict(collections.Counter)
now=lambda m,s: s=='?' or v(s)<=REL[m]
o=['# Parity ledger','','## Purpose','','Every function each module offers to a person, with its level (CAP-2), its way (CAP-3) and the module version from which that way works. Generated from the modules\' own contracts read on 2026-12-23; never edited by hand. Before the version of `From`, the way is `awaited`; for the commands of Mergus, `guide` (MER-2.5). On one computer with Mergus alone, what says 1.4.0 can begin with its local door (REQ-1.8).','','**Depends on:** `../kernel/capabilities.md`.','']
def need(m,f,l,w):
    """What the function waits for."""
    if m=='accipiter': return 'REQ-3.6' if w=='guide' and l=='reserved' else 'REQ-3.10' if l=='change' and w=='direct' and not f.startswith('Register') else '—'
    if m=='ornis': return 'Only on its console, by design' if re.match('Rescue|Uninstall',f) else 'REQ-5.7' if l=='observe' else 'REQ-5.12'
    if m=='mergus':
        c=f.strip('`').replace('mergus ','')
        if w=='direct': return {'observe':'REQ-1.1, REQ-1.2','prepare':'REQ-1.1, REQ-1.12','change':'REQ-1.11'}[l]
        if re.match(r'restore$|migrate|upgrade|self update',c): return 'REQ-5.12, or its command without `ornis`'
        return 'Only on that computer, by its nature' if re.match('ui|completions|init|bug-report|backup runbook',c) else 'REQ-1.6'
    if m=='ceyx' and w!='direct':
        if l=='observe': return 'REQ-4.15'
        return 'REQ-4.14' if re.search(r'Entry: `(rename|set_tags|move)`|PATCH /me',f) else 'REQ-4.4'
    return '—'
tot=collections.Counter()
for m in ('accipiter','ceyx','mergus','menura','ornis'):
    rs=[r for r in rows if r[0]==m]
    o+=[f'## {m.capitalize()} ({len(rs)})','','| Function | Level | Way | From | Needs |','|---|---|---|---|---|']
    for _,f,l,w,s in rs:
        o.append(f'| {f} | `{l}` | `{w}` | {"to confirm" if s=="?" else s} | {need(m,f,l,w)} |')
        c=cnt[m]; c['all']+=1; c[w]+=1; c['now']+=now(m,s) and w!='guide' and s!='?'
    o.append('')
s=['| Module | Functions | direct | handoff | guide | Usable now, not only explained |','|---|---|---|---|---|---|']
for m,c in cnt.items():
    s.append(f"| {m} | {c['all']} | {c['direct']} | {c['handoff']} | {c['guide']} | {c['now']} |"); tot.update(c)
s.append(f"| **All** | {tot['all']} | {tot['direct']} | {tot['handoff']} | {tot['guide']} | {tot['now']} |")
o[8:8]=['## Totals','']+s+['']
open(OUT,'w').write('\n'.join(o)+'\n'); print('\n'.join(s)); print(sum(1 for r in rows if r[2]=='reserved'),'reserved', sum(1 for r in rows if r[2]=='change'),'change'); sys.exit(bool(missing))
