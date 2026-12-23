"""Every Ceyx route the ledger calls `direct` must be open to a program (CON-28.2, CON-28.3)."""
import os, re
# folder that holds the clones of the modules; run from the root of this repository
B=os.environ.get('ORNIS_REPOS','..').rstrip('/')+'/ceyx/spec/contracts/'; h=open(B+'http.md').read()
open_=set('view interact receipt explore what_changed export model_explorer personal_views favorites own_activity create edit library download_definition'.split())
s=h[h.index('**CON-27.1.**'):h.index('**CON-27.2.**')]; led=open('spec/reference/parity-ledger.md').read().split('## Ceyx')[1].split('## Mergus')[0]
for l in s.split('\n'):
    if re.match(r'^\| `(GET|POST|PATCH|DELETE)',l):
        c=[x.strip() for x in l.split('|')]; who=set(re.findall(r'`(\w+)`',c[4])); key=c[1].split('`')[1]
        row=[r for r in led.split('\n') if r.startswith('| `'+key+'`')]
        if row and '`direct`' in row[0]:
            why=('closed list CON-28.3' if re.search(r'/(links|admin|host|public)|/me/sessions|PATCH /me',key) else 'action '+','.join(who-open_) if who-open_ else '')
            if why: print('NOT OPEN',key,'->',why)
