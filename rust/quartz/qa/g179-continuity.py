"""G179 signed monotonic receipt continuity. .dlw"""
import importlib.util,hashlib
from pathlib import Path
s=importlib.util.spec_from_file_location('inventory',Path(__file__).with_name('g178-inventory.py')); I=importlib.util.module_from_spec(s);s.loader.exec_module(I)
A=I.J.A; C=I.J.K.Q.C

def validate(m):
    if type(m) is not dict or set(m)!={'ledger','rows'} or not A.hex64(m['ledger']) or m['ledger']==A.ZERO or type(m['rows']) is not list or len(m['rows'])>8192:raise ValueError('manifest')
    last=''
    for r in m['rows']:
        if type(r) is not list or len(r)!=4 or not A.hex64(r[0]) or r[0]==A.ZERO or r[0]<=last or not A.hex64(r[1]):raise ValueError('row')
        if not ((r[2]=='ISSUED' and r[3] is None) or (r[2]=='CONSUMED' and A.hex64(r[3]))):raise ValueError('state')
        last=r[0]
    return {r[0]:r for r in m['rows']}

def message(c):
    if type(c) is not dict or set(c)!={'ledger','generation','previous','inventory'} or any(not A.hex64(c[k]) for k in ('ledger','previous','inventory')) or c['ledger']==A.ZERO or c['inventory']==A.ZERO:raise ValueError('claim')
    n=c['generation']
    if type(n) is not int or not 0<=n<=A.MAX or (n==0)!=(c['previous']==A.ZERO):raise ValueError('generation')
    return b'G179\0'+C.F.encode(c)

def fingerprint(c,sig):
    if type(sig) is not bytes or len(sig)!=64:raise ValueError('signature')
    return hashlib.sha256(message(c)+sig).hexdigest()

def auth(c,sig,key,pin,ledger,minimum,m):
    validate(m)
    if type(minimum) is not int or not 0<=minimum<=A.MAX or c['generation']<minimum or c['ledger']!=ledger or m['ledger']!=ledger or c['inventory']!=I.fingerprint(m) or fingerprint(c,sig)!=pin:raise ValueError('anchor')
    if type(key) is not bytes or len(key)!=32:raise ValueError('key')
    A.Ed25519PublicKey.from_public_bytes(key).verify(sig,message(c))

def advance(path,ledger,constitution_key,roster_key,trust,key,minimum,prior,prior_sig,prior_pin,prior_manifest,current,sig,pin):
    auth(prior,prior_sig,key,prior_pin,ledger,minimum,prior_manifest)
    m=I.snapshot(path,ledger,constitution_key,roster_key,trust)
    auth(current,sig,key,pin,ledger,minimum,m)
    if current['generation']!=prior['generation']+1 or current['previous']!=prior_pin:raise ValueError('ancestry')
    old=validate(prior_manifest);new=validate(m)
    for nonce,r in old.items():
        q=new.get(nonce)
        if q is None or q[1]!=r[1] or (r[2]=='CONSUMED' and q!=r):raise ValueError('historical reversal')
    # A snapshot may include new rows already consumed between observations.
    return dict(manifest=m,added=len(new.keys()-old.keys()),consumed=sum(r[2]=='ISSUED' and new[n][2]=='CONSUMED' for n,r in old.items()),authority='HOLD')
