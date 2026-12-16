#!/usr/bin/env python3
"""FOAM-066: bounded paired-loss anytime confidence sequence; synthetic qualification."""
from fractions import Fraction
from math import log,sqrt
import json
ALPHAS=(Fraction(1,5),Fraction(1,10),Fraction(1,20),Fraction(1,100))
PROBS=(Fraction(0),Fraction(1,4),Fraction(1,2),Fraction(3,4),Fraction(1))
DEPTH=16
def radius(n,alpha):
    return sqrt(2*log(2*n*(n+1)/float(alpha))/n)
def bounds(n,plus,alpha):
    avg=(2*plus-n)/n
    return max(-1.,avg-radius(n,alpha)),min(1.,avg+radius(n,alpha))
checks=0; results=[]
for p in PROBS:
    mu=2*p-1
    for alpha in ALPHAS:
        states={(0,False):Fraction(1)}
        for n in range(1,DEPTH+1):
            nxt={}
            for (plus,ever),mass in states.items():
                assert p*1+(1-p)*(-1)==mu
                checks+=1
                for value,prob in ((-1,1-p),(1,p)):
                    if not prob: continue
                    s=plus+(value==1)
                    lo,hi=bounds(n,s,alpha)
                    excluded=float(mu)<lo-1e-12 or float(mu)>hi+1e-12
                    key=(s,ever or excluded)
                    nxt[key]=nxt.get(key,Fraction(0))+mass*prob
            states=nxt
            assert sum(states.values(),Fraction(0))==1
            checks+=1
            crossing=sum((mass for (_,hit),mass in states.items() if hit),Fraction(0))
            assert crossing<=alpha
            checks+=1
            for (s,_),mass in states.items():
                lo,hi=bounds(n,s,alpha)
                assert -1<=lo<=hi<=1
                checks+=1
        results.append({'p_plus':str(p),'mean':str(mu),'alpha':str(alpha),
                        'crossing_through_depth_16':str(crossing),'terminal_states':len(states)})
report={'generation':'FOAM-066','model':'synthetic paired loss in {-1,+1}; general bound [-1,+1]',
        'assumption':'constant conditional mean E[D_t | past] = mu',
        'method':'Hoeffding-Azuma union-bound confidence sequence, alpha/(n(n+1)) spending',
        'depth':DEPTH,'parameter_cases':len(results),'assertions_passed':checks,'failed_assertions':0,'results':results,
        'scope':'Exact rational branching probability; real-number boundaries from floating-point log/sqrt. Synthetic model only.'}
print(json.dumps(report,indent=2))
