"""G145 signed temporal custody checkpoint; observation only. .dlw"""
import importlib.util,re
from pathlib import Path
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PublicKey
s=importlib.util.spec_from_file_location('gate',Path(__file__).with_name('g141-gate.py')); G=importlib.util.module_from_spec(s);s.loader.exec_module(G)
ZERO='0'*64
MAX=2**64-1
def hex64(x):return isinstance(x,str) and re.fullmatch('[0-9a-f]{64}',x) is not None
def validate(c):
    if type(c) is not dict or set(c)!={'ledger','generation','previous','journal','discovery'}:raise ValueError('schema')
    if not all(hex64(c[k]) for k in ('ledger','previous','journal','discovery')) or any(c[k]==ZERO for k in ('ledger','journal','discovery')):raise ValueError('digest')
    n=c['generation']
    if type(n) is not int or not 0<=n<=MAX or (n==0)!=(c['previous']==ZERO):raise ValueError('generation/predecessor')
def observe(journal,store,ledger,generation,previous):
    j=G.C.I.snapshot(journal,ledger);d=G.D.snapshot(journal,store,ledger)
    c=dict(ledger=ledger,generation=generation,previous=previous,journal=G.C.I.fingerprint(j),discovery=G.U.R.digest(b'G145-discovery\0'+G.U.R.canonical(d)))
    validate(c);return c
def message(c):
    validate(c);return b'G145\0'+G.U.R.canonical(c)
def fingerprint(c,sig):
    if type(sig) is not bytes or len(sig)!=64:raise ValueError('signature length')
    return G.U.R.digest(message(c)+sig)
def verify(journal,store,ledger,c,sig,key,pin,minimum):
    validate(c)
    if type(minimum) is not int or not 0<=minimum<=MAX or c['generation']<minimum or c['ledger']!=ledger:raise ValueError('highwater/ledger')
    if type(key) is not bytes or len(key)!=32 or fingerprint(c,sig)!=pin:raise ValueError('key/pin')
    Ed25519PublicKey.from_public_bytes(key).verify(sig,message(c))
    if observe(journal,store,ledger,c['generation'],c['previous'])!=c:raise ValueError('inventory mismatch')
    return dict(checkpoint=c,authority='HOLD')
