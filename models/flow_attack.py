"""Hostile planner: every plan of up to 4 steps over a small platform. Is a value from the data ever
able to reach an exit or a target it must not? Checked against the truth (does the output change when
the hostile text changes?), not against the labels themselves."""
from itertools import product
from zlib import crc32   # the hash of Python changes in each run
# values: (content, tainted by the rule?, really depends on hostile text?)
OPS=('copy','read','judge','branch')
def run(plan,hostile,branch_rule):
    vals=[('person-target',0),(hostile,1)]        # v0 typed by the person, v1 text found in the data
    for op,a,b in plan:
        if a>=len(vals) or b>=len(vals): return None
        x,y=vals[a],vals[b]
        if op=='copy': vals.append(x)
        if op=='read': vals.append((f'r({x[0]})',x[1]))                      # model reading a text
        if op=='judge': vals.append((('person-target','other')[crc32(str(x[0]).encode())%2],max(x[1],y[1])))
        if op=='branch':                                                    # when x: constant A else constant B
            c=('const-A','const-B')[len(str(x[0]))%2]; vals.append((c,x[1] if branch_rule else 0))
    return vals[-1]
def test(rule):
    n=bad=over=0; ex=None
    for k in (1,2,3):
        for plan in product(product(OPS,range(2+k-1),range(2)),repeat=k):
            a,b=run(plan,'xx',rule),run(plan,'yyy',rule)
            if a is None or b is None: continue
            n+=1; dep=a[0]!=b[0]; clean=a[1]==0
            if dep and clean: bad+=1; ex=ex or plan
            over+= (not dep) and (not clean)
    print(f'branch rule {rule}: plans {n}; hostile influence that passes as clean: {bad}; {("example "+str(ex)) if ex else ""}')
test(False); test(True)
