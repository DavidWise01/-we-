"""G173 roster-bound challenge agreement over exact G172 custody. .dlw"""
import hashlib,importlib.util
from pathlib import Path
s=importlib.util.spec_from_file_location('constitution',Path(__file__).with_name('g172-constitution.py')); K=importlib.util.module_from_spec(s);s.loader.exec_module(K)
A=K.A; R=K.Q.C.load('g162-admission')

def message(o):
    if type(o) is not dict or set(o)!={'ledger','generation','constitution','roster','challenge'}:raise ValueError('schema')
    R.message(dict(ledger=o['ledger'],generation=o['generation'],custody=o['constitution'],roster=o['roster'],challenge=o['challenge']))
    return b'G173\0'+K.F.encode(o)

def verify(anchor,receipts,forks,anchor_key,custody_key,roster_key,key,c,sig,pin,minimum,constitution,o,expected,signatures):
    msg=message(o);message(expected)
    if o!=expected or (o['ledger'],o['generation'],o['constitution'])!=(c['ledger'],c['generation'],pin):raise ValueError('observation binding')
    a,asig,ak,ap,am=constitution
    if ak!=roster_key or ap!=o['roster']:raise ValueError('roster binding')
    roster=A.verify(a,asig,ak,ap,o['ledger'],am)['roster']
    if type(signatures) is not dict or set(signatures)!=set(roster):raise ValueError('witness set')
    for k in roster:
        if type(signatures[k]) is not bytes or len(signatures[k])!=64:raise ValueError('signature')
        A.Ed25519PublicKey.from_public_bytes(k).verify(signatures[k],msg)
    result=K.verify(anchor,receipts,forks,anchor_key,custody_key,roster_key,key,c,sig,pin,minimum)
    return dict(agreement=3,fingerprint=hashlib.sha256(msg+b''.join(k+signatures[k] for k in roster)).hexdigest(),fork_records=len(result['rows']),atomic=False,independent_custody='UNVERIFIED',authority='HOLD')
