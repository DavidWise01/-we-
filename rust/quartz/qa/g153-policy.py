"""G153 authenticated resource policy; observation only. .dlw"""
import hashlib,json,re
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PublicKey
ZERO='0'*64
MAX=2**64-1
LIMITS={'journal_bytes':512*1024**2,'journal_entries':8192,'store_bytes':512*1024**2,'store_entries':8192}
def validate(p):
    if type(p) is not dict or set(p)!={'ledger','generation','previous',*LIMITS}:raise ValueError('schema')
    for k in ('ledger','previous'):
        if type(p[k]) is not str or not re.fullmatch('[0-9a-f]{64}',p[k]):raise ValueError('digest')
    n=p['generation']
    if p['ledger']==ZERO or type(n) is not int or not 0<=n<=MAX or (n==0)!=(p['previous']==ZERO):raise ValueError('ancestry')
    for k,v in LIMITS.items():
        if type(p[k]) is not int or not 0<=p[k]<=v:raise ValueError('capacity')
def message(p):
    validate(p);return b'G153\0'+json.dumps(p,sort_keys=True,separators=(',',':')).encode('ascii')
def fingerprint(p,sig):
    if type(sig) is not bytes or len(sig)!=64:raise ValueError('signature')
    return hashlib.sha256(message(p)+sig).hexdigest()
def verify(p,sig,key,pin,ledger,minimum):
    validate(p)
    if type(minimum) is not int or not 0<=minimum<=MAX or p['generation']<minimum or p['ledger']!=ledger:raise ValueError('highwater/ledger')
    if type(key) is not bytes or len(key)!=32 or fingerprint(p,sig)!=pin:raise ValueError('trust anchor')
    Ed25519PublicKey.from_public_bytes(key).verify(sig,message(p))
    return dict(policy=p.copy(),authority='HOLD')
def advance(prior,prior_sig,prior_pin,current,sig,pin,key,ledger,minimum):
    verify(prior,prior_sig,key,prior_pin,ledger,minimum)
    verify(current,sig,key,pin,ledger,minimum)
    if current['generation']!=prior['generation']+1 or current['previous']!=prior_pin:raise ValueError('successor ancestry')
    return dict(policy=current.copy(),expanded=sorted(k for k in LIMITS if current[k]>prior[k]),authority='HOLD')
