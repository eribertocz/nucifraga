"""Protocols between replicas, every order explored: feeds (STO-1.12), slices of a limit (LIM-2.6), a grant given again (IDN-3.7),
packing (FMT-3.8), the clock (FMT-3.7) and uses of mandates (MND-1.8). Each one beside the design that fails. Run: python3 replicas.py"""
from collections import deque
def explore(start, steps, bad, final=None):
    seen={start:None}; todo=deque([start])
    while todo:
        s=todo.popleft(); nx=list(steps(s))
        if bad(s) or (final and not nx and final(s)):
            p=[]
            while seen[s]: s,a=seen[s]; p.append(a)
            return 'VIOLATION: '+', '.join(p[::-1])
        for a,n in nx:
            if n not in seen: seen[n]=(s,a); todo.append(n)
    return f'ok, {len(seen)} states'

# 1 feed. A receives a mission: writes event1 and announcement in some order; may crash. B then C take over dead feed.
# takeover steps for each taker: 'mark' (old feed taken), 'announce' (own feed), 'own' (event in stream)
def feed(announce_first, takeover):
    A=('ann','ev') if announce_first else ('ev','ann')
    # state: a_pos(0..2), a_dead, event, answered, feeds announced set, takenover set, takers ((pos,dead,seen)..), owner
    R=('A','B','C')
    def steps(s):
        apos,dead,ev,feeds,taken,tk,done=s
        if not dead:
            if apos<2:
                w=A[apos]; yield 'A:'+w,(apos+1,dead,ev or w=='ev',feeds|({'A'} if w=='ann' else set()),taken,tk,done)
            yield 'A dies',(apos,True,ev,feeds,taken,tk,done)
        for i,me in ((0,'B'),(1,'C')):
            pos,dd,src=tk[i]
            put=lambda t:tuple(t if j==i else tk[j] for j in (0,1))
            if dd: continue
            if src is None:
                for o,isdead in (('A',dead),('B',tk[0][1])):
                    if o!=me and isdead and o in feeds and o not in taken: yield f'{me} begins with feed of {o}',(apos,dead,ev,feeds,taken,put((0,dd,o)),done)
                # own open work
                if me in feeds and ev and not done: yield f'{me} ends the mission',(apos,dead,ev,feeds,taken,tk,True)
            else:
                if pos<len(takeover):
                    w=takeover[pos]
                    yield f'{me}:{w} {src}',(apos,dead,ev,feeds|({me} if w=='announce' else set()),taken|({src} if w=='mark' else set()),put((pos+1,dd,src)),done)
                else: yield f'{me} finished',(apos,dead,ev,feeds,taken,put((0,dd,None)),done)
            if me=='B': yield 'B dies',(apos,dead,ev,feeds,taken,put((pos,True,src)),done)   # C never dies
    # lost: nothing more can happen, the mission exists, not ended, and A dead
    return explore((0,False,False,frozenset(),frozenset(),((0,False,None),(0,False,None)),False),steps,lambda s:False,lambda s:s[2] and not s[6] and s[1])
print('feed: event, then announce           ',feed(False,('announce','mark')))
print('feed as STO-1.12                     ',feed(True,('announce','mark')))
print('feed: announce first; mark before own',feed(True,('mark','announce')))

# 2 allowance. limit 4, slice 2. A,B. A may be taken for dead while only slow.
def allow(giveback):
    # state: free, slices(a,b), spent recorded(a,b), inflight, truly spent total, A taken over?
    def steps(s):
        free,sl,rec,fl,tot,taken=s
        for i in (0,1):
            rep=lambda t,v:tuple(v if j==i else t[j] for j in (0,1))
            if free>=2 and sl[i]==0: yield f'{"AB"[i]} reserves 2',(free-2,rep(sl,2),rec,fl,tot,taken)
            if sl[i]-rec[i]-fl[i]>0 and not fl[i]: yield f'{"AB"[i]} calls the model (1)',(free,sl,rec,rep(fl,1),tot+1,taken)
            if fl[i]: yield f'{"AB"[i]} writes its usage',(free,sl,rep(rec,rec[i]+1),rep(fl,0),tot,taken)
        if not taken and sl[0]:
            back=sl[0]-rec[0] if giveback else 0
            yield f'mark of A 30 s old; B takes over its feed, gives back {back}',(free+back,sl,rec,fl,tot,True)
        if sl[1] and rec[1]==sl[1] and free>=2: yield 'B reserves 2 more',(free-2,(sl[0],sl[1]+2),rec,fl,tot,taken)
    return explore((4,(0,0),(0,0),(0,0),0,False),steps,lambda s:s[4]>4)
print('allowance, given back on a takeover   ',allow(True)); print('  as LIM-2.6                         ',allow(False))

# 3b grant stream deleted at its end and born again: slept replica
def reborn(fresh):
    def steps(s):
        phase,ev,at=s   # ev: frozenset of (gen, n)
        if phase==0: yield 'grant ends, stream deleted',(1,frozenset(),at)
        if phase==1: yield 'person gives it again: events 1,2',(2,frozenset({(2,1),(2,2)}),at)
        if at=='asleep':
            # A had read up to 3, writes 4 (or with a new name per grant, in the old stream)
            if fresh: yield 'A wakes, writes in the old stream',(phase,ev,'left')
            elif not any(n==4 for _,n in ev) and phase>0: yield 'A wakes, writes 4 renewing(old token)',(phase,ev|{(1,4)},'calls')
        if at=='calls': yield 'A is refused, reads: one renewing of its token at most -> REMOVED',(phase,ev,'REMOVED')
        if phase==2 and not any(n==3 for _,n in ev): yield 'B writes 3',(2,ev|{(2,3)},at)
    return explore((0,frozenset({(1,1),(1,2),(1,3)}),'asleep'),steps,lambda s:s[2]=='REMOVED' and s[0]==2 or ((1,4) in s[1] and (2,3) in s[1]))
print('grant given again, same name         ',reborn(False)); print('  one stream for all, as IDN-3.7     ',reborn(True))

# 4 pack with a reader/backup going number by number
def pack(again):
    N=3
    def steps(s):
        here,packed,pos,res=s
        if not packed: yield 'pack written',(here,True,pos,res)
        else:
            for b in here: yield f'batch {b} deleted',(here-{b},packed,pos,res)
        if res is None:
            if pos==0: yield ('reads the pack' if packed else 'no pack'),(here,packed,1,'whole' if packed else None)
            elif pos in here: yield f'reads batch {pos}',(here,packed,pos+1,'whole' if pos==N else None)
            elif again and packed: yield 'looks again, reads the pack',(here,packed,pos,'whole')
            else: yield f'no batch {pos}: the stream ends here',(here,packed,pos,'SHORT')
    return explore((frozenset({1,2,3}),False,0,None),steps,lambda s:s[3]=='SHORT')
print('read or backup during a pack         ',pack(False)); print('  as FMT-3.8                         ',pack(True))
def two(cas):
    def steps(s):
        here,p,q=s; # p: content of pack or None ; q: per packer (read upto, state)
        for i in (0,1):
            r,st=q[i]; put=lambda *t:tuple(t if j==i else q[j] for j in (0,1))
            if st=='read':
                if r==0 and p is not None: yield f'{i} sees a pack',(here,p,put(r,'end'))
                elif r+1 in here: yield f'{i} reads {r+1}',(here,p,put(r+1,'read'))
                else: yield f'{i} end at {r}',(here,p,put(r,'write'))
            if st=='write':
                if cas and p is not None: yield f'{i} refused',(here,p,put(r,'end'))
                else: yield f'{i} writes pack of {r}',(here,r,put(r,'del'))
            if st=='del' and here: b=min(here); yield f'{i} deletes {b}',(here-{b},p,put(r,'del'))
    return explore((frozenset({1,2,3}),None,((1,'read'),(1,'read'))),steps,lambda s:s[1] is not None and s[1]<3)
print('two packers, replacing write         ',two(False)); print('  created only if it does not exist  ',two(True))

# 5 clock: hours. last seal at 0; true time 1; clock jumps to 20000 h.
def clock(latch):
    def steps(s):
        now,seal,unconf,exp=s
        if now==1: yield 'clock jumps two years',(17521,seal,unconf or False,exp)
        bad=now<seal or now-seal>48
        yield 'activity: a seal is written',(now,now,(unconf or bad) if latch else False,exp)
        if not bad and not unconf and now>1: yield 'daily expiry: all older than 400 days deleted',(now,seal,unconf,True)
    return explore((1,0,False,False),steps,lambda s:s[3])
print('clock, each seal believed            ',clock(False)); print('  as FMT-3.7                         ',clock(True))

# 6 shared limit
def uses(rule):
    st=[]                                  # uses/<h>
    out=[]
    for m,total in (('M1',10),('M2',10)):  # M1 ends by its uses, then M2 is granted
        n=0; start=len(st)
        while (len(st) if rule=='as written' else len(st)-start)<total: st.append(m); n+=1
        out.append((m,n))
    return out
print('mandate signed anew after one that used its 10:',uses('as written'),uses('since own start'))

# 7 a slow replica whose feed is taken over. The stream is a tuple of events; each number is created once.
def slow(settle, kind):
    # kind 'mission': born at event 1; 'approval': the proposal exists, the approval is its next event
    # A: reads the end, writes, works; may sleep at any point. B: announces, reads the end, writes taken, marks the feed.
    base=() if kind=='mission' else ('open',)
    def steps(s):
        st,a,aend,b,bend,mark,acts,asked=s
        def owner(): return 'A' if a in('work',) else None
        # A
        if a=='write':
            if len(st)==aend: yield 'A writes',(st+('A',),'work',aend+1,b,bend,mark,acts,asked)
            else:
                stop=any(e=='taken' for e in st) or mark
                yield 'A is refused, reads',(st,'stop' if stop else 'write',len(st),b,bend,mark,acts,asked)
        if a=='work' and 'A' not in acts:
            if len(st)==aend: yield 'A begins',(st+('beginA',),a,aend+1,b,bend,mark,acts+('A',),asked)
            else: yield 'A is refused, stops',(st,'stop',aend,b,bend,mark,acts,asked)
        if a in('write','work') and mark: yield 'A sees its feed taken',(st,'stop',aend,b,bend,mark,acts,asked)
        # B
        if b=='read': yield 'B reads the end',(st,a,aend,'put',len(st),mark,acts,asked)
        if b=='put':
            born='A' in st[:bend]
            if not settle and not born: yield 'B ignores what is not born',(st,a,aend,'mark',bend,mark,acts,asked)
            elif len(st)==bend: yield 'B writes taken',(st+('taken',),a,aend,'mark' ,bend+1,mark,acts,asked)
            else: yield 'B is refused, reads again',(st,a,aend,'put',len(st),mark,acts,asked)
        if b=='mark': yield 'B marks the feed',(st,a,aend,'own' if 'taken' in st else 'end',bend,True,acts,asked)
        if b=='own' and 'A' in st and not acts: yield 'B begins',(st+('beginB',),a,aend,'end',bend,mark,acts+('B',),asked)
        # the client was not answered and asks again with the same key; only what is not born begins, at any replica
        if a=='stop' and mark and 'A' not in st and not asked: yield 'asked again: C begins',(st+('beginC',),a,aend,b,bend,mark,acts+('C',),True)
    return explore((base,'write',len(base),'read',0,False,(),False),steps,lambda s:len(s[6])>1,lambda s:not s[6])
for k in ('mission','approval'):
    print(f'slow replica, {k}: unborn ignored  ',slow(False,k)); print('  settled, as STO-1.12               ',slow(True,k))

# 8 a grant stream that continues in the next one and is deleted, with a replica asleep
def continued(look):
    # streams: k -> last event number, or 'gone'; A read stream 1 up to 2 and sleeps before writing 3
    def steps(s):
        top,gone,a,mine=s                  # top: greatest k; gone: k below this deleted; mine: A's renewing lies in deleted 1
        if top<3: yield f'stream {top} closes and {top+1} begins',(top+1,gone,a,mine)
        if gone<top-1: yield f'stream {gone+1} deleted',(top,gone+1,a,mine)
        if a=='asleep':
            if gone>=1: yield 'A writes renewing in the deleted one',(top,gone,'wrote',True)
            elif top>1: yield 'A is refused, reads continued',(top,gone,'ok',mine)
            else: yield 'A writes renewing 3: valid',(top,gone,'valid',mine)
        if a=='wrote': yield (('A sees a greater k, deletes it',(top,gone,'ok',False)) if look else ('A calls with an old token',(top,gone,'BAD',True)))
    return explore((1,0,'asleep',False),steps,lambda s:s[2]=='BAD')
print('grant stream continued, no look      ',continued(False)); print('  looks for a greater <k>, IDN-3.7   ',continued(True))

# feeds built again after a restore (STO-1.12): two open things in the storage and no feed; every start may be cut anywhere
def rebuild(only_who_listed):
    # feeds: ((announced, says rebuilt, taken over), ..., the last is that of the running start); pc: 'take','list','ready','dead'
    def steps(s):
        feeds,pc,starts=s; me=feeds[-1] if feeds else None
        put=lambda ann,reb:feeds[:-1]+((ann,reb,0),)
        if pc=='dead':
            if starts<4: yield 'start',(feeds+((frozenset(),0,0),),'take',starts+1)
            return
        yield 'cut',(feeds,'dead',starts)
        if pc=='take':
            old=[i for i,f in enumerate(feeds[:-1]) if not f[2]]
            if not old: yield 'nothing more to take',(feeds,'ready' if any(f[1] for f in feeds) else 'list',starts); return
            i=old[0]; f=feeds[i]; rest=f[0]-me[0]
            if rest: yield 'announces one of it',(put(me[0]|{min(rest)},me[1]),pc,starts)
            elif not me[1] and (f[1] or not only_who_listed): yield 'repeats rebuilt',(put(me[0],1),pc,starts)
            else: yield 'taken over',(feeds[:i]+((f[0],f[1],1),)+feeds[i+1:],pc,starts)
        if pc=='list':
            rest={1,2}-me[0]
            if rest: yield 'lists one',(put(me[0]|{min(rest)},me[1]),pc,starts)
            else: yield 'rebuilt',(put(me[0],1),'ready',starts)
    return explore(((),'dead',0),steps,lambda s:s[1]=='ready' and s[0][-1][0]!={1,2})
right,wrong=rebuild(True),rebuild(False)
print('feeds built again, `rebuilt` first written only by who ended the list:',right); print('  written by whoever takes over:',wrong)
assert right.startswith('ok') and wrong.startswith('VIOLATION')
