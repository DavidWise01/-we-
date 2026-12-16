#!/usr/bin/env python3
"""FOAM-067: IID empirical-Bernstein anytime sequence, synthetic finite trees."""
from fractions import Fraction as F
from collections import defaultdict
from math import log,sqrt
import json
alphas=(F(1,5),F(1,10),F(1,20))
models=(('constant_negative',(F(1),F(0),F(0))),
 ('sparse_negative',(F(3,4),F(1,4),F(0))),
 ('symmetric',(F(1,4),F(1,2),F(1,4))),
 ('positive_bias',(F(1,10),F(1,5),F(7,10))))
def bounds(n,s,ss,a):
 if n<2:return (-1.,1.)
 v=max(0.,(ss-s*s/n)/(n-1))
 z=log(4*n*(n+1)/float(a))
 r=sqrt(2*v*z/n)+14*z/(3*(n-1))
 return max(-1.,s/n-r),min(1.,s/n+r)
checks=0; rows=[]
for name,probs in models:
 mu=sum(v*p for v,p in zip((-1,0,1),probs))
 for a in alphas:
  states={(0,0,False):F(1)}
  for n in range(1,10):
   nxt=defaultdict(F)
   for (s,ss,hit),mass in states.items():
    for v,p in zip((-1,0,1),probs):
     if not p:continue
     ns=s+v; nsq=ss+v*v; lo,hi=bounds(n,ns,nsq,a)
     bad=not(lo-1e-12<=float(mu)<=hi+1e-12)
     nxt[(ns,nsq,hit or bad)]+=mass*p
     assert lo<=hi and -1<=lo<=1 and -1<=hi<=1
     checks+=1
   states=nxt
   assert sum(states.values(),F(0))==1
   checks+=1
   crossing=sum((mass for (_,_,hit),mass in states.items() if hit),F(0))
   assert crossing<=a
   checks+=1
  rows.append({'model':name,'mean':str(mu),'alpha':str(a),'crossing_by_depth_9':str(crossing)})
for name,seq in (('constant_negative',[-1]*400),('balanced_alternating',[-1,1]*200),('sparse_negative',[-1]*375+[0]*25)):
 n=len(seq); s=sum(seq);ss=sum(v*v for v in seq)
 lo,hi=bounds(n,s,ss,F(1,20))
 r=sqrt(2*log(2*n*(n+1)/.05)/n)
 samplevar=max(0.,(ss-s*s/n)/(n-1))
 raw=sqrt(2*samplevar*log(4*n*(n+1)/.05)/n)+14*log(4*n*(n+1)/.05)/(3*(n-1))
 rows.append({'width_comparison':name,'empirical_bernstein_radius':raw,'clipped_half_width':(hi-lo)/2,'hoeffding_azuma_radius':r})
 checks+=1
print(json.dumps({'generation':'FOAM-067','assertions_passed':checks,'failed_assertions':0,'parameter_cases':12,'depth':9,'results':rows,'scope':'synthetic IID data only'},indent=2))
