#!/usr/bin/env python3
"""FOAM-063: exact finite-tree Ville qualification for adaptive survival."""
from fractions import Fraction as F
import json

q_choices=(F(1,4), F(1,2), F(3,4))
r_choices=(F(1,2), F(3,4), F(1))
alpha_choices=(F(1,2),F(1,4),F(1,10))
checks=0
cases=0
largest_excess=F(-1)

for seed in range(18):
    for depth in range(1,7):
        for alpha in alpha_choices:
            cases+=1
            nodes=[(F(1),F(1),True,False,0)]
            for t in range(depth):
                new=[]
                for mass,Q,alive,hit,hist in nodes:
                    if not alive:
                        new.append((mass,Q,False,hit,hist))
                        continue
                    q=q_choices[(seed+hist+t)%3]
                    r=r_choices[(seed//3+2*hist+t)%3]
                    p=q*r
                    new.append((mass*(1-p),Q*q,False,hit,hist*2))
                    q_next=Q*q
                    next_hit=hit or (F(1,q_next)>=F(1,alpha))
                    new.append((mass*p,q_next,True,next_hit,hist*2+1))
                    checks+=1
                    assert F(0)<=p<=q
                nodes=new
                assert sum((n[0] for n in nodes),F(0))==1
                checks+=1
                expectation=sum((mass/Q for mass,Q,alive,_,_ in nodes if alive),F(0))
                assert expectation<=1
                checks+=1
                crossing=sum((mass for mass,_,_,hit,_ in nodes if hit),F(0))
                assert crossing<=alpha
                largest_excess=max(largest_excess,crossing-alpha)
                checks+=1
print(json.dumps({
  "generation":"FOAM-063",
  "model":"synthetic dependent adaptive survival tree",
  "arithmetic":"exact rational",
  "cases":cases,
  "assertions_passed":checks,
  "failed_assertions":0,
  "max_crossing_minus_alpha":str(largest_excess),
  "depth_max":6,
  "claim":"finite-tree check only; Ville bound is proved analytically"
},indent=2))
