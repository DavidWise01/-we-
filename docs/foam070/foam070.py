#!/usr/bin/env python3
"""FOAM-070: variance-optimal IPW assignment, synthetic qualification."""
from fractions import Fraction as F
import json
from pathlib import Path

checks=0
examples=[]
def second_moment(a,b,p):
    return a*a/p+b*b/(1-p)
def optimal(a,b,eta):
    if a+b==0: return eta
    return max(eta,min(1-eta,a/(a+b)))
for a_i in range(11):
 for b_i in range(11):
  a,b=F(a_i,10),F(b_i,10)
  for eta in (F(1,10),F(1,5),F(3,10),F(2,5)):
   p=optimal(a,b,eta)
   obj=second_moment(a,b,p)
   assert eta<=p<=1-eta;checks+=1
   assert p*(a/p)+(1-p)*(-b/(1-p))==a-b;checks+=1
   for z in range(1,1000):
    candidate=F(z,1000)
    if not (eta<=candidate<=1-eta):continue
    assert obj<=second_moment(a,b,candidate);checks+=1
   if a+b>0 and eta<a/(a+b)<1-eta:
    assert obj==(a+b)**2;checks+=1
   if (a_i,b_i,eta) in ((2,8,F(1,10)),(8,2,F(1,10))):
    vhalf=second_moment(a,b,F(1,2))-(a-b)**2
    vopt=obj-(a-b)**2
    examples.append({'a':str(a),'b':str(b),'eta':str(eta),'pi_opt':str(p),'variance_equal':str(vhalf),'variance_opt':str(vopt),'variance_reduction_fraction':str((vhalf-vopt)/vhalf)})
for seed in range(9):
 histories=[(F(1),tuple())]
 for t in range(4):
  new=[]
  for mass,h in histories:
   pi=F(1+(seed+sum(h)+t)%4,5)
   a=F(1+(seed+2*t)%5,5)
   b=F(1+(seed+t)%4,4)
   assert pi*(a/pi)+(1-pi)*(-b/(1-pi))==a-b;checks+=1
   new.append((mass*pi,h+(1,)))
   new.append((mass*(1-pi),h+(0,)))
  histories=new
  assert sum((p for p,_ in histories),F(0))==1;checks+=1
report={'generation':'FOAM-070','model':'synthetic deterministic potential losses with adaptive randomized assignment','assertions_passed':checks,'failed_assertions':0,'grid_points':999,'loss_pairs':121,'exploration_floors':['1/10','1/5','3/10','2/5'],'history_seeds':9,'history_depth':4,'examples':examples,'theorem':'pi_opt=clip(sqrt(E[L_A^2])/(sqrt(E[L_A^2])+sqrt(E[L_E^2])),eta,1-eta)','limitations':'Deterministic losses illustrate formula; non-deterministic potential losses require second moment estimation. Predictable pi and overlap required.'}
Path(__file__).with_name('foam070-results.json').write_text(json.dumps(report,indent=2)+'\n')
print(json.dumps(report,indent=2))
