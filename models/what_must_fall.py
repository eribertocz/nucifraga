"""Smallest sets of parts that must fall for each harm. Writes the table of THR-8 (`--table`).
The rules are the design's own claims: this checks their consequences together, not that the code obeys.
"no act" is the variant of IDN-3.6 where the provider gives the permission to change without an act of the
person. That of `ornis` asks for the passkey each time, except for a mandate (IDN-3.8)."""
from itertools import combinations
import sys
P=('model','machine','recovery code','host','sign-in provider','service','storage','installation key','signing key',
   'person\'s device','administrator\'s device','outside copy','a person signing now')
D,A,I,S,N="person's device","administrator's device",'sign-in provider','service','a person signing now'
# whoever deceives one signature can register a passkey of their own (24 h, told to all) and keep it
AS_PERSON=[{D},{'recovery code',I},{A,I},{'machine',I},{S,N}]
RULES={
 'Approve a high risk as another person':AS_PERSON,
 'An auditor accepts a false approval of high risk':AS_PERSON,
 'The same, of medium or low risk, which the service signs (FMT-2.4)':[{S},{D},{I}],
 'Make a change of medium or low risk without that person':[{D},{I},{S,N}],
 'The same, "no act"':[{D},{I},{S}],
 'Make a change of high risk that the module does not check':AS_PERSON,
 'The same, "no act" ':AS_PERSON+[{S}],
 'Make a `reserved` change, which the module checks':AS_PERSON,
 'Govern the policy as a new administrator':[{A},{'recovery code',I},{'machine',I},{S,N}],
 'Read what is kept':[{S},{'host'},{I},{D},{'storage','installation key'}],
 'Read a locked conversation':[{D},{S,N}],
 'Cut the end of the record unnoticed':[{'outside copy',S},{'outside copy','storage'}],
 'Rewrite the record unnoticed':[{'outside copy',S},{'outside copy','storage','signing key'}]}
def smallest(rules):
    m=[]
    for k in range(1,4):
        for c in combinations(P,k):
            s=set(c)
            if not any(x<=s for x in m) and any(r<=s for r in rules): m.append(s)
    return m
rows=[(h.strip(),'; or '.join(' + '.join(x for x in P if x in s) for s in smallest(r))) for h,r in RULES.items()]
if '--table' in sys.argv:
    print('| Harm | What must fall |\n|---|---|'); [print(f'| {h} | {w} |') for h,w in rows]
else:
    for h,w in rows: print(h,':',w)
    print('the model alone reaches:',[h for h,r in RULES.items() if {'model'} in smallest(r)] or 'nothing')
