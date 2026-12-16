#!/usr/bin/env python3
"""FOAM-064 exact anytime e-value qualification (synthetic conditional null)."""
from fractions import Fraction as F
from pathlib import Path
import json

P0=F(1,2)
PA=F(3,4)
PE=F(1,4)
DEPTH=12
ALPHAS=(F(1,5),F(1,10),F(1,20),F(1,100))

def state(s,n):
    a=(PA/P0)**s*((1-PA)/(1-P0))**(n-s)
    e=(PE/P0)**s*((1-PE)/(1-P0))**(n-s)
    return a,e,(a+e)/2

checks=0
records=[]
paths=[(0,tuple(False for _ in ALPHAS))]
for n in range(DEPTH+1):
    values=[state(s,n) for s,_ in paths]
    for i in range(3):
        assert sum((v[i] for v in values),F(0))==2**n
        checks+=1
    for j,alpha in enumerate(ALPHAS):
        crossing=sum(1 for _,hits in paths if hits[j])
        assert F(cross,2**n)<=alpha
        checks+=1
    if n in (0,1,2,4,8,12):
        records.append({"depth":n,"paths":len(paths),
            "crossing_probabilities":{str(alpha):str(F(sum(1 for _,hits in paths if hits[j]),2**n))
            for j,alpha in enumerate(ALPHAS)}})
    if n==DEPTH:break
    next_paths=[]
    for s,hits in paths:
        for outcome in (0,1):
            ns=s+outcome
            a,e,mix=state(ns,n+1)
            nh=tuple(hit or mix>=1/alpha for hit,alpha in zip(hits,ALPHAS))
            next_paths.append((ns,nh))
        old,plus,minus=state(s,n),state(s+1,n+1),state(s,n+1)
        for j in range(3):
            assert (plus[j]+minus[j])/2==old[j]
            checks+=1
    paths=next_paths

for n in range(DEPTH+1):
    for s in range(n+1):
        a,e,mix=state(s,n)
        assert mix==(a+e)/2
        checks+=1

report={"generation":"FOAM-064","model":"synthetic paired-policy signs; conditional fair-coin null",
"null":"P(A-better | history)=1/2","directional_alternatives":["3/4","1/4"],
"arithmetic":"exact fractions","tree_max_depth":DEPTH,"leaf_histories":2**DEPTH,
"assertions_passed":checks,"failed_assertions":0,"anytime_crossing_summary":records,
"limits":"This verifies a synthetic null and finite depths, not real quantum policy outcomes or the unbounded theorem."}
print(json.dumps(report,indent=2))
