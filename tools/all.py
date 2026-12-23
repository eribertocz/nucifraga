"""Every check of the specification, one after another. Run at the root: python3 tools/all.py"""
import subprocess,sys,os
root=os.path.dirname(os.path.dirname(os.path.abspath(__file__))); failed=[]
env={**os.environ,'PYTHONDONTWRITEBYTECODE':'1'}
for name in ('coverage','index','contracts','requests','texts','check'):
    p=subprocess.run([sys.executable,f'{root}/tools/{name}.py'],cwd=f'{root}/spec' if name=='check' else root,env=env,capture_output=True,text=True)
    out='\n'.join(l for l in p.stdout.splitlines() if not l.startswith('undef')).strip(); bad=p.returncode!=0 or (name=='check' and 'dup {}' not in p.stdout)
    print(f'{"FAILS" if bad else "ok   "} {name}: {out[-1500:] if bad else out.splitlines()[-1][:150]}'); 
    if bad: failed.append(name); print(p.stderr[-1500:])
sys.exit(f'failed: {", ".join(failed)}' if failed else 0)
