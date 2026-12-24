"""What can somebody with full access to storage do to the audit record without being noticed?"""
import hashlib, hmac, copy
K=b'key held outside storage'; H=lambda *a: hashlib.sha256('|'.join(map(str,a)).encode()).hexdigest()
def build(n,chain,seal_every):
    out=[];prev='0'
    for i in range(n):
        r={'n':i,'body':f'act{i}'}
        if chain: r['prev']=prev; r['h']=H(i,r['body'],prev); prev=r['h']
        out.append(r)
        if seal_every and (i+1)%seal_every==0: out[-1]['seal']=hmac.new(K,f"{i}{prev}".encode(),'sha256').hexdigest()
    return out
def ok(rs,chain,seal,outside,every):
    prev='0'
    for i,r in enumerate(rs):
        if r['n']!=i: return False
        if chain:
            if r['prev']!=prev or r['h']!=H(i,r['body'],prev): return False
            prev=r['h']
            if seal and (i+1)%every==0 and r.get('seal')!=hmac.new(K,f"{i}{prev}".encode(),'sha256').hexdigest(): return False
    if outside is not None:      # last seal copied outside: (number, hash)
        n,h=outside
        if len(rs)<=n or rs[n]['h']!=h: return False
    return True
def rechain(rs):                 # the attacker recomputes hashes but has no key
    prev='0'
    for i,r in enumerate(rs):
        r['n']=i
        if 'h' in r: r['prev']=prev; r['h']=H(i,r['body'],prev); prev=r['h']
    return rs
def attacks(rs):
    a=copy.deepcopy(rs); a[5]['body']='other'; yield 'alter one',a
    a=copy.deepcopy(rs); a[5]['body']='other'; yield 'alter one and recompute',rechain(a)
    a=copy.deepcopy(rs); del a[5]; yield 'delete one and recompute',rechain(a)
    a=copy.deepcopy(rs); yield 'cut the last 4',a[:-4]
    a=copy.deepcopy(rs); yield 'cut back to an earlier seal',a[:10]
for name,ch,ev,out in (('numbers only',0,0,0),('chain',1,0,0),('chain and seals with a key',1,5,0),('chain, seals and last seal kept outside',1,5,1)):
    rs=build(24,ch,ev); o=(19,rs[19]['h']) if out else None
    assert ok(rs,ch,ev,o,ev or 1)
    print(f'{name}: unnoticed ->',[n for n,a in attacks(rs) if ok(a,ch,ev,o,ev or 1)] or 'none of these')
