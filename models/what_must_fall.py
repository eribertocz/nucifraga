"""Smallest sets of compromised parts that reach each harm, before and after the second version.
Rules are monotone: goal <- any of these sets. The rules are the design's own claims, so this checks
their consequences together, not that each one is true of the code."""
from itertools import combinations
P=('model','machine','recovery code','host','sign-in provider','service','storage','installation key','person device','second administrator','outside copy','a person approving now')
COMMON={'read what is kept':[{'service'},{'storage','installation key'}],
        'cut or rewrite the record unnoticed':[{'storage','installation key','outside copy'},{'service','outside copy'}]}
BEFORE={**COMMON,
 'read what is kept':COMMON['read what is kept']+[{'host'},{'sign-in provider'},{'person device'}],
 'approve a high risk as another person':[{'sign-in provider'},{'service'},{'person device'}],
 'change something without that person':[{'service'},{'host'},{'APPROVE'}],
 'an auditor accepts a false approval':[{'service'},{'sign-in provider'},{'person device'}]}
AFTER={**COMMON,
 'read what is kept':COMMON['read what is kept']+[{'host'},{'sign-in provider'},{'person device'}],
 'read a locked conversation':[{'person device'},{'service','a person approving now'}],
 'approve a high risk as another person':[{'person device'},{'sign-in provider','second administrator'}],
 'make a medium change without that person':[{'service','a person approving now'},{'sign-in provider'},{'person device'}],
 'make a high change without that person':[{'service','a person approving now'},{'APPROVE'}],
 'an auditor accepts a false approval':[{'person device'},{'sign-in provider','second administrator'}],
 'govern the policy as a new administrator':[{'sign-in provider'}]}
# after the review of 2026-12-23: an administrator counts only if accepted by the signature of another (APR-4.16)
# after its second reading: recovery signs with the code (APR-4.14); nobody can sign -> 72 h in sight of all (APR-4.18)
SLOW={'machine','sign-in provider'}
REVIEWED={**AFTER,'govern the policy as a new administrator':[{'second administrator'},SLOW],
 'approve a high risk as another person':AFTER['approve a high risk as another person']+[{'recovery code','sign-in provider'},SLOW]}
def reach(s,rules,goal):
    return any(all((x in s) if x!='APPROVE' else reach(s,rules,'approve a high risk as another person') for x in c) for c in rules[goal])
for n,R in (('FIRST VERSION',BEFORE),('SECOND VERSION',AFTER),('AFTER THE REVIEW',REVIEWED)):
    print(n)
    for g in R:
        m=[]
        for k in range(1,4):
            for c in combinations(P,k):
                s=set(c)
                if not any(x<=s for x in m) and reach(s,R,g): m.append(s)
        print('  ',g,':',' | '.join(' + '.join(sorted(x)) for x in m))
    print('   model alone reaches:',[g for g in R if reach({'model'},R,g)] or 'nothing')
