"""G188 signed recovery commitment over expectation and inventory. .dlw"""
import hashlib,importlib.util
from pathlib import Path
def load(name):
    s=importlib.util.spec_from_file_location(name,Path(__file__).with_name(name+'.py')); m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
E=load('g186-expectation'); I=load('g187-inventory'); A=E.A; encode=E.encode

def message(c):
    if type(c) is not dict or set(c)!={'ledger','generation','previous','expectation','inventory'}:raise ValueError('schema')
    if any(not A.hex64(c[k]) or c[k]==A.ZERO for k in ('ledger','expectation','inventory')) or not A.hex64(c['previous']):raise ValueError('digest')
    n=c['generation']
    if type(n) is not int or not 0<=n<=A.MAX or (n==0)!=(c['previous']==A.ZERO):raise ValueError('generation')
    return b'G188\0'+encode(c)

def fingerprint(c,sig):
    if type(sig) is not bytes or len(sig)!=64:raise ValueError('signature')
    return hashlib.sha256(message(c)+sig).hexdigest()

def auth(c,sig,key,pin,ledger,minimum):
    if type(minimum) is not int or not 0<=minimum<=A.MAX or fingerprint(c,sig)!=pin or c['ledger']!=ledger or c['generation']<minimum:raise ValueError('anchor')
    if type(key) is not bytes or len(key)!=32:raise ValueError('key')
    A.Ed25519PublicKey.from_public_bytes(key).verify(sig,message(c))

def manifest(m,ledger):
    if type(m) is not dict or set(m)!={'ledger','rows'} or m['ledger']!=ledger or type(m['rows']) is not list or len(m['rows'])>I.MAX_ROWS:raise ValueError('manifest')
    rows={}
    for r in m['rows']:
        if type(r) is not list or len(r)!=4 or type(r[1]) is not int or not 1<=r[1]<=A.MAX or any(not A.hex64(r[k]) or r[k]==A.ZERO for k in (0,2,3)) or r[0] in rows:raise ValueError('row')
        rows[r[0]]=r
    if list(rows)!=sorted(rows):raise ValueError('order')
    return rows

def bound(c,sig,pin,e,es,m,key,expectation_key,ledger,minimum):
    auth(c,sig,key,pin,ledger,minimum); rows=manifest(m,ledger)
    E.auth(e,es,expectation_key,c['expectation'],ledger,0)
    if I.fingerprint(m)!=c['inventory']:raise ValueError('inventory binding')
    if e['required'] and not any(r[2:]==[e['predecessor'],e['successor']] for r in rows.values()):raise ValueError('required head missing')
    return rows

def verify(store,c,sig,pin,e,es,key,expectation_key,head_key,ledger,minimum):
    m=I.snapshot(store,head_key,ledger);bound(c,sig,pin,e,es,m,key,expectation_key,ledger,minimum)
    return dict(manifest=m,required=e['required'],authority='HOLD',independent_custody='UNVERIFIED')

def advance(store,old,current,key,expectation_key,head_key,ledger,minimum):
    a,asig,ap,ae,aes,am=old;b,bsig,bp,be,bes=current
    prior=bound(a,asig,ap,ae,aes,am,key,expectation_key,ledger,minimum)
    if b['generation']!=a['generation']+1 or b['previous']!=ap:raise ValueError('ancestry')
    result=verify(store,b,bsig,bp,be,bes,key,expectation_key,head_key,ledger,minimum)
    if b['expectation']!=a['expectation']:E.advance(ae,aes,a['expectation'],be,bes,b['expectation'],expectation_key,ledger,0)
    now=manifest(result['manifest'],ledger)
    if any(now.get(k)!=v for k,v in prior.items()):raise ValueError('historical omission')
    return result
