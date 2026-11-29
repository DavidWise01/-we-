"""G157 challenge-bound witness agreement. No independence or authority claim. .dlw"""
import hashlib,json,secrets,re
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PublicKey

def challenge():return secrets.token_hex(32)
def message(c):
    if type(c) is not dict or set(c)!={'ledger','generation','custody','challenge'}:raise ValueError('schema')
    if any(type(c[k]) is not str or not re.fullmatch('[0-9a-f]{64}',c[k]) or c[k]=='0'*64 for k in ('ledger','custody','challenge')):raise ValueError('digest')
    if type(c['generation']) is not int or not 0<=c['generation']<2**64:raise ValueError('generation')
    return b'G157\0'+json.dumps(c,sort_keys=True,separators=(',',':')).encode('ascii')
def verify(c,expected,roster,signatures):
    msg=message(c);message(expected)
    if c!=expected:raise ValueError('challenge or commitment mismatch')
    if type(roster) is not tuple or len(roster)!=3 or any(type(k) is not bytes or len(k)!=32 for k in roster) or len(set(roster))!=3:raise ValueError('roster')
    if type(signatures) is not dict or set(signatures)!=set(roster):raise ValueError('witness set')
    for k in roster:
        sig=signatures[k]
        if type(sig) is not bytes or len(sig)!=64:raise ValueError('signature')
        Ed25519PublicKey.from_public_bytes(k).verify(sig,msg)
    return dict(agreement=3,independent_custody='UNVERIFIED',authority='HOLD',fingerprint=hashlib.sha256(msg+b''.join(k+signatures[k] for k in sorted(roster))).hexdigest())
