"""G180 signed external trust envelope; no independent custody claim. .dlw"""
import hashlib,importlib.util
from pathlib import Path
s=importlib.util.spec_from_file_location('continuity',Path(__file__).with_name('g179-continuity.py')); T=importlib.util.module_from_spec(s);s.loader.exec_module(T)
A=T.A; K=T.I.J.K; encode=T.C.F.encode

def message(c):
    if type(c) is not dict or set(c)!={'ledger','generation','previous','constitution','roster','highwater'}:raise ValueError('schema')
    n=c['generation']
    if not A.hex64(c['ledger']) or c['ledger']==A.ZERO or not A.hex64(c['previous']) or type(n) is not int or not 0<=n<=A.MAX or (n==0)!=(c['previous']==A.ZERO):raise ValueError('ancestry')
    for name in ('constitution','roster','highwater'):
        a=c[name]
        if type(a) is not dict or set(a)!={'key','pin','generation'} or any(not A.hex64(a[k]) or a[k]==A.ZERO for k in ('key','pin')) or type(a['generation']) is not int or not 0<=a['generation']<=A.MAX:raise ValueError('component')
    return b'G180\0'+encode(c)

def fingerprint(c,sig):
    if type(sig) is not bytes or len(sig)!=64:raise ValueError('signature')
    return hashlib.sha256(message(c)+sig).hexdigest()

def auth(c,sig,key,pin,ledger,minimum):
    if type(minimum) is not int or not 0<=minimum<=A.MAX or fingerprint(c,sig)!=pin or c['ledger']!=ledger or c['generation']<minimum:raise ValueError('trust anchor')
    if type(key) is not bytes or len(key)!=32:raise ValueError('root key')
    A.Ed25519PublicKey.from_public_bytes(key).verify(sig,message(c))

def verify(path,c,sig,key,pin,ledger,minimum,constitution,roster,highwater,rows):
    auth(c,sig,key,pin,ledger,minimum)
    for name,component,module in (('constitution',constitution,K),('roster',roster,A),('highwater',highwater,T)):
        claim,signature=component; a=c[name]
        if claim['ledger']!=ledger or claim['generation']!=a['generation'] or module.fingerprint(claim,signature)!=a['pin']:raise ValueError('component identity')
    cc,cs=constitution;rc,rs=roster;hc,hs=highwater
    ck,rk,hk=[bytes.fromhex(c[n]['key']) for n in ('constitution','roster','highwater')]
    K.auth(cc,cs,ck,c['constitution']['pin'],cc['generation'],rows)
    A.verify(rc,rs,rk,c['roster']['pin'],ledger,rc['generation'])
    trust={(c['constitution']['pin'],c['roster']['pin']):(rows,cc['generation'],rc['generation'])}
    m=T.I.snapshot(path,ledger,ck,rk,trust)
    T.auth(hc,hs,hk,c['highwater']['pin'],ledger,hc['generation'],m)
    return dict(manifest=m,authority='HOLD',independent_custody='UNVERIFIED')

def advance(prior,prior_sig,prior_pin,current,sig,pin,key,ledger,minimum):
    auth(prior,prior_sig,key,prior_pin,ledger,minimum);auth(current,sig,key,pin,ledger,minimum)
    if current['generation']!=prior['generation']+1 or current['previous']!=prior_pin:raise ValueError('succession')
    for n in ('constitution','roster','highwater'):
        if current[n]!=prior[n]:raise ValueError('component rotation not supported')
    return dict(authority='HOLD',independent_custody='UNVERIFIED')
