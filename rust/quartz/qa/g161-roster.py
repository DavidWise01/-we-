"""G161 authenticated witness constitution. .dlw"""
import hashlib,json,re
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PublicKey
ZERO='0'*64
MAX=2**64-1

def hex64(x):return type(x) is str and re.fullmatch('[0-9a-f]{64}',x) is not None

def message(c):
    if type(c) is not dict or set(c)!={'ledger','generation','previous','witnesses'}:raise ValueError('schema')
    if not hex64(c['ledger']) or c['ledger']==ZERO or not hex64(c['previous']):raise ValueError('digest')
    n=c['generation'];w=c['witnesses']
    if type(n) is not int or not 0<=n<=MAX or (n==0)!=(c['previous']==ZERO):raise ValueError('ancestry')
    if type(w) is not list or len(w)!=3 or any(not hex64(k) or k==ZERO for k in w) or w!=sorted(set(w)):raise ValueError('roster')
    return b'G161\0'+json.dumps(c,sort_keys=True,separators=(',',':')).encode('ascii')

def fingerprint(c,sig):
    if type(sig) is not bytes or len(sig)!=64:raise ValueError('signature')
    return hashlib.sha256(message(c)+sig).hexdigest()

def verify(c,sig,key,pin,ledger,minimum):
    m=message(c)
    if type(minimum) is not int or not 0<=minimum<=MAX or c['generation']<minimum or c['ledger']!=ledger:raise ValueError('highwater')
    if type(key) is not bytes or len(key)!=32 or fingerprint(c,sig)!=pin:raise ValueError('anchor')
    Ed25519PublicKey.from_public_bytes(key).verify(sig,m)
    return dict(roster=tuple(bytes.fromhex(k) for k in c['witnesses']),independent_custody='UNVERIFIED',authority='HOLD')

def advance(prior,prior_sig,prior_pin,current,sig,pin,key,ledger,minimum):
    verify(prior,prior_sig,key,prior_pin,ledger,minimum)
    result=verify(current,sig,key,pin,ledger,minimum)
    if current['generation']!=prior['generation']+1 or current['previous']!=prior_pin:raise ValueError('successor')
    return result
