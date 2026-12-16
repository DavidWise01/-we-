#!/usr/bin/env python3
"""FOAM-068: IID bounded paired-loss hybrid confidence sequence.
Exact rational probability tree, float concentration boundaries; synthetic only.
"""
from collections import defaultdict
from fractions import Fraction as F
from math import log, sqrt
import json
from pathlib import Path

ALPHAS=(F(1,5),F(1,10),F(1,20))
SPLITS=(F(1,2),F(1,4))
MODELS=(
    ('constant-negative',(F(1),F(0),F(0))),
    ('mostly-negative',(F(3,4),F(1,4),F(0))),
    ('symmetric',(F(1,4),F(1,2),F(1,4))),
    ('positive-biased',(F(1,10),F(1,5),F(7,10))),
)
DEPTH=8

def intervals(n,s,ss,alpha,split):
    mu=s/n
    ah=float(alpha*split)
    ab=float(alpha*(1-split))
    rh=sqrt(2*log(2*n*(n+1)/ah)/n)
    if n<2:
        rb=float('inf')
    else:
        variance=max(0.0,(ss-s*s/n)/(n-1))
        z=log(4*n*(n+1)/ab)
        rb=sqrt(2*variance*z/n)+14*z/(3*(n-1))
    h=(max(-1.0,mu-rh),min(1.0,mu+rh))
    b=(max(-1.0,mu-rb),min(1.0,mu+rb))
    hybrid=(max(h[0],b[0]),min(h[1],b[1]))
    return h,b,hybrid,rh,rb

checks=0
cases=[]
for name,probs in MODELS:
    true=sum((v*p for v,p in zip((-1,0,1),probs)),F(0))
    for alpha in ALPHAS:
        for split in SPLITS:
            states={(0,0,False,False,False):F(1)}
            maxcross=F(0)
            for n in range(1,DEPTH+1):
                nxt=defaultdict(F)
                for (s,ss,badh,badb,badu),mass in states.items():
                    for value,prob in zip((-1,0,1),probs):
                        if prob==0:continue
                        ns=s+value;nss=ss+value*value
                        h,b,u,rh,rb=intervals(n,ns,nss,alpha,split)
                        checks+=1;assert all(-1<=x<=1 for interval in (h,b,u) for x in interval)
                        checks+=1;assert h[0]<=h[1] and b[0]<=b[1] and u[0]<=u[1]
                        checks+=1;assert u[0]>=h[0] and u[1]<=h[1] and u[0]>=b[0] and u[1]<=b[1]
                        newh=badh or not (h[0]-1e-12<=float(true)<=h[1]+1e-12)
                        newb=badb or not (b[0]-1e-12<=float(true)<=b[1]+1e-12)
                        newu=badu or not (u[0]-1e-12<=float(true)<=u[1]+1e-12)
                        checks+=1;assert newu==(newh or newb)
                        nxt[(ns,nss,newh,newb,newu)]+=mass*prob
                states=nxt
                checks+=1;assert sum(states.values(),F(0))==1
                ch=sum((mass for (*_,flag,__,___),mass in states.items() if flag),F(0))
                cb=sum((mass for (*_,flag,__),mass in states.items() if flag),F(0))
                cu=sum((mass for (*_,flag),mass in states.items() if flag),F(0))
                checks+=1;assert ch<=alpha*split
                checks+=1;assert cb<=alpha*(1-split)
                checks+=1;assert cu<=alpha and cu<=ch+cb
                maxcross=max(maxcross,cu)
            cases.append({'model':name,'mean':str(true),'alpha':str(alpha),'hoeffding_split':str(split),
                          'exclusion_probability_depth8':str(maxcross), 'terminal_states':len(states)})

examples=[]
for label,seq in [
    ('constant-negative',[-1]*400),
    ('mostly-negative',[-1]*375+[0]*25),
    ('alternating',[-1,1]*200),
]:
    n=len(seq);s=sum(seq);ss=sum(x*x for x in seq)
    h,b,u,rh,rb=intervals(n,s,ss,F(1,20),F(1,2))
    checks+=1;assert u[1]-u[0]<=min(h[1]-h[0],b[1]-b[0])+1e-12
    examples.append({'history':label,'n':n,'sample_mean':s/n,'Hoeffding_radius':rh,
                     'Bernstein_radius':rb,'hybrid_interval':list(u),
                     'hybrid_width':u[1]-u[0]})
report={'generation':'FOAM-068','model':'synthetic IID ternary paired losses in {-1,0,+1}',
        'method':'union-bound hybrid confidence sequence; preallocated alpha shares',
        'max_tree_depth':DEPTH,'cases':len(cases),'assertions_passed':checks,'failed_assertions':0,
        'configurations':cases,'reference_histories':examples,
        'scope':'Exact rational branching probabilities; floating-point radii. No physical quantum evidence.'}
if __name__=='__main__':
    out=Path(__file__).with_name('foam068-results.json')
    out.write_text(json.dumps(report,indent=2)+'\n',encoding='utf8')
    print('FOAM-068',checks,'/',checks,'PASS; cases',len(cases),'failed 0')
    print('report:',out)
