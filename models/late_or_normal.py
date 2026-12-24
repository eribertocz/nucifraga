"""When is 'nothing new for days' worth a note? Fixed 7 days against the usual rhythm of each table. Invented loads."""
import random; random.seed(3)
def gaps(kind,n):
    out=[]; day=0
    for _ in range(n):
        if kind=='daily': g=1
        elif kind=='working days': g=3 if day%7==4 else 1
        elif kind=='weekly': g=7
        else: g=random.choice([28,30,31])
        day+=g; out.append(max(.1,g+random.gauss(0,.12*min(g,3))))
    return out
print(f"{'rhythm':13} | fixed 7 d: false/100 loads, notices a stop after | learned: false/100 loads, notices after")
for k in ('daily','working days','weekly','monthly'):
    h=gaps(k,30); limit=max(h)*1.25+.1; f=gaps(k,5000)
    print(f"{k:13} | {100*sum(x>7 for x in f)/5000:5.1f}  {7:5.1f} d | {100*sum(x>limit for x in f)/5000:5.1f}  {limit:5.1f} d")
