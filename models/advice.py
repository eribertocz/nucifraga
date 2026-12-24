"""You act where the week was worst. Did the advice work? Invented data; the true effect is known."""
import random, statistics as st
random.seed(7); Z=20; N=4000; SD=8
def world(effect):
    level=[random.gauss(100,5) for _ in range(Z)]
    hist=[[random.gauss(l,SD) for l in level] for _ in range(8)]
    now=[random.gauss(l,SD) for l in level]
    base=[st.mean(h[i] for h in hist) for i in range(Z)]
    drop=[now[i]-base[i] for i in range(Z)]; w=min(range(Z),key=lambda i:drop[i])
    shock=random.gauss(0,6)                                   # something that moves every zone
    after=[random.gauss(l,SD)+shock+(effect if i==w else 0) for i,l in enumerate(level)]
    naive=after[w]-now[w]                                     # after against the bad week
    others=[after[i]-base[i] for i in range(Z) if i!=w]
    fair=(after[w]-base[w])-st.mean(others); s=st.stdev(others)
    return naive>0, fair>1.73*s, naive, fair
for e in (0,8,16,24):
    r=[world(e) for _ in range(N)]
    print(f'true effect {e:>2}: "it worked" comparing with the bad week {100*st.mean(x[0] for x in r):5.1f}% (seems {st.mean(x[2] for x in r):5.1f}) | comparing with its usual and the other zones {100*st.mean(x[1] for x in r):5.1f}% (seems {st.mean(x[3] for x in r):5.1f})')
