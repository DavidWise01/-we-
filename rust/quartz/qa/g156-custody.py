"""G156 signed joint custody envelope and fork continuity. .dlw"""
import importlib.util, hashlib, os, fcntl
from pathlib import Path

def load(name):
    s=importlib.util.spec_from_file_location(name,Path(__file__).with_name(name+'.py'));m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
F=load('g155-forks');P=F.P;H=load('g145-highwater')

def inventory(root,key,ledger):
    fd=os.open(root,os.O_RDONLY|os.O_DIRECTORY|os.O_NOFOLLOW)
    try:
        fcntl.flock(fd,fcntl.LOCK_SH)
        return {'ledger':ledger,'rows':[list(r) for r in F.scan(fd,key,ledger)]}
    finally:os.close(fd)

def root(m):return hashlib.sha256(b'G156-forks\0'+F.encode(m)).hexdigest()

def message(c):
    if type(c) is not dict or set(c)!={'ledger','generation','previous','checkpoint','policy','forks'}:raise ValueError('schema')
    if not all(H.hex64(c[k]) for k in ('ledger','previous','checkpoint','policy','forks')) or any(c[k]==H.ZERO for k in ('ledger','checkpoint','policy','forks')):raise ValueError('digest')
    n=c['generation']
    if type(n) is not int or not 0<=n<=H.MAX or (n==0)!=(c['previous']==H.ZERO):raise ValueError('ancestry')
    return b'G156\0'+F.encode(c)

def fingerprint(c,sig):
    if type(sig) is not bytes or len(sig)!=64:raise ValueError('signature')
    return hashlib.sha256(message(c)+sig).hexdigest()

def auth(c,sig,key,pin,ledger,minimum):
    if type(minimum) is not int or not 0<=minimum<=H.MAX or fingerprint(c,sig)!=pin or c['ledger']!=ledger or c['generation']<minimum:raise ValueError('anchor')
    if type(key) is not bytes or len(key)!=32:raise ValueError('key')
    H.Ed25519PublicKey.from_public_bytes(key).verify(sig,message(c))

def verify(journal,store,forks,ledger,c,sig,key,pin,minimum,temporal,policy):
    auth(c,sig,key,pin,ledger,minimum)
    t,ts,tk,tp,tm=temporal;p,ps,pk,pp,pm=policy
    if (tp,pp)!=(c['checkpoint'],c['policy']):raise ValueError('component pins')
    H.verify(journal,store,ledger,t,ts,tk,tp,tm);P.verify(p,ps,pk,pp,ledger,pm)
    m=inventory(forks,pk,ledger)
    if root(m)!=c['forks']:raise ValueError('fork root')
    return dict(manifest=m,authority='HOLD')

def advance(journal,store,forks,ledger,prior,prior_sig,prior_pin,prior_manifest,c,sig,key,pin,minimum,temporal,policy):
    auth(prior,prior_sig,key,prior_pin,ledger,minimum)
    if prior_manifest['ledger']!=ledger or root(prior_manifest)!=prior['forks']:raise ValueError('prior inventory')
    if c['generation']!=prior['generation']+1 or c['previous']!=prior_pin:raise ValueError('successor ancestry')
    result=verify(journal,store,forks,ledger,c,sig,key,pin,minimum,temporal,policy)
    if not set(map(tuple,prior_manifest['rows']))<=set(map(tuple,result['manifest']['rows'])):raise ValueError('fork omission')
    return result
