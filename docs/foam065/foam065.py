#!/usr/bin/env python3
"""FOAM-065 exact Bernoulli beta-mixture confidence-sequence verifier."""
from fractions import Fraction as F
from math import factorial
import json

def e_value(n,s,p):
    return F(factorial(s)*factorial(n-s),factorial(n+1))/(p**s*(1-p)**(n-s))
checks=0
results=[]
for p in (F(1,4),F(1,2),F(3,4)):
 for alpha in (F(1,5),F(1,10),F(1,20)):
  states={(0,False):F(1)}
  for n in range(13):
   assert sum(states.values(),F(0))==1;checks+=1
   crossed=sum((v for (s,hit),v in states.items() if hit),F(0))
   assert crossed<=alpha;checks+=1
   for (s,hit),mass in states.items():
    old=e_value(n,s,p)
    assert old>=0;checks+=1
    if n<12:
     assert p*e_value(n+1,s+1,p)+(1-p)*e_value(n+1,s,p)==old
     checks+=1
   if n==12:
    results.append({'p':str(p),'alpha':str(alpha),'crossing':str(crossed)})
    break
   new={}
   for (s,hit),mass in states.items():
    for x,prob in ((0,1-p),(1,p)):
     ns=s+x
     nh=hit or e_value(n+1,ns,p)>=1/alpha
     new[(ns,nh)]=new.get((ns,nh),F(0))+mass*prob
   states=new
for n in range(13):
 for s in range(n+1):
  assert e_value(n,s,F(1,2))>=0
  checks+=1
print(json.dumps({'generation':'FOAM-065','exact_checks':checks,'failed':0,'cases':9,'depth':12,'results':results},indent=2))
