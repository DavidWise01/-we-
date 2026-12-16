#!/usr/bin/env python3
"""FOAM-069: exact adaptive-assignment inverse-probability qualification.

Potential outcomes are deterministic in {0,1}. Only one outcome observed
per randomized assignment. The policy uses past assignment history only.
The confidence sequence uses Hoeffding-Azuma and alpha/(n(n+1)) spending.
"""
from fractions import Fraction as F
from collections import defaultdict
from math import log, sqrt
import json

DEPTH = 9
ALPHAS = (F(1,5), F(1,10), F(1,20), F(1,100))
ETAS = (F(1,4), F(1,3), F(2,5))
POTENTIALS = ((0,0), (0,1), (1,0), (1,1))
checks = 0
summaries = []

def propensity(history, eta):
    digit = (history.bit_count() + 2 * history + 1) % 3
    return (eta, F(1,2), 1-eta)[digit]

def radius(n, alpha, eta):
    return sqrt(2 * log(2*n*(n+1)/float(alpha))/n) / float(eta)

for y_a, y_e in POTENTIALS:
 for eta in ETAS:
  for alpha in ALPHAS:
   delta=F(y_a-y_e)
   paths={(0,F(0),False): F(1)}
   for n in range(1, DEPTH+1):
    nxt=defaultdict(F)
    for (history,total,crossed),mass in paths.items():
     pi=propensity(history,eta)
     assert eta<=pi<=1-eta; checks+=1
     assert pi*F(y_a,1)/pi + (1-pi)*(-F(y_e,1)/(1-pi)) == delta
     checks+=1
     for action,prob,term in ((1,pi,F(y_a,1)/pi),(0,1-pi,-F(y_e,1)/(1-pi))):
      newtotal=total+term
      est=float(newtotal)/n
      r=radius(n,alpha,eta)
      lo=max(-1.,est-r); hi=min(1.,est+r)
      assert lo<=hi and lo<=1 and hi>=-1;checks+=1
      bad=not(lo-1e-12<=float(delta)<=hi+1e-12)
      nxt[(history*2+action,newtotal,crossed or bad)]+=mass*prob
    paths=nxt
    mass_total=sum(paths.values(),F(0))
    assert mass_total==1;checks+=1
    crossing=sum((v for (h,t,hit),v in paths.items() if hit),F(0))
    assert crossing<=alpha;checks+=1
    if n==DEPTH:
     summaries.append({'potential_A':y_a,'potential_E':y_e,'eta':str(eta),'alpha':str(alpha),
                      'crossing_probability_depth_9':str(crossing),'terminal_histories':len(paths)})

report={'generation':'FOAM-069','model':'sequential randomized assignments, deterministic binary potential losses',
        'assumptions':['known predictable propensity bounded eta<=pi<=1-eta',
                       'random assignment independent of potential losses conditional on past',
                       'constant conditional mean potential-loss difference'],
        'method':'inverse-probability-weighted differences and Hoeffding-Azuma spending',
        'depth':DEPTH,'cases':len(summaries),'assertions_passed':checks,'failed_assertions':0,
        'results':summaries,'scope':'exact finite synthetic assignment trees, not quantum lattice evidence'}
print(json.dumps(report,indent=2))
