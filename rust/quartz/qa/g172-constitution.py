"""G172 signed custody constitution, fixed receipt identity. .dlw"""
import importlib.util, hashlib, sqlite3
from pathlib import Path
from contextlib import closing
s=importlib.util.spec_from_file_location('forks',Path(__file__).with_name('g171-forks.py')); F=importlib.util.module_from_spec(s);s.loader.exec_module(F)
Q=F.Q; A=Q.A; D=Q.C.load('g169-identity')

def inventory(path,key,ledger):
    with closing(sqlite3.connect(Path(path).resolve().as_uri()+'?mode=ro',uri=True)) as db:
        db.execute('BEGIN')
        return sorted(r[0] for r in F.scan(db,key,ledger))

def root(rows):
    if type(rows) is not list or len(rows)>F.MAX_ROWS or any(not A.hex64(x) for x in rows) or rows!=sorted(set(rows)):raise ValueError('fork inventory')
    return hashlib.sha256(b'G172-forks\0'+F.encode(rows)).hexdigest()

def message(c):
    if type(c) is not dict or set(c)!={'ledger','generation','previous','identity','forks'}:raise ValueError('schema')
    D.validate(c['identity']);n=c['generation']
    if c['ledger']!=c['identity']['ledger'] or not A.hex64(c['previous']) or not A.hex64(c['forks']) or c['forks']==A.ZERO:raise ValueError('binding')
    if type(n) is not int or not 0<=n<=A.MAX or (n==0)!=(c['previous']==A.ZERO):raise ValueError('generation')
    return b'G172\0'+F.encode(c)

def fingerprint(c,sig):
    if type(sig) is not bytes or len(sig)!=64:raise ValueError('signature')
    return hashlib.sha256(message(c)+sig).hexdigest()

def auth(c,sig,key,pin,minimum,rows):
    if type(minimum) is not int or not 0<=minimum<=A.MAX or fingerprint(c,sig)!=pin or c['generation']<minimum or root(rows)!=c['forks']:raise ValueError('anchor')
    if type(key) is not bytes or len(key)!=32:raise ValueError('key')
    A.Ed25519PublicKey.from_public_bytes(key).verify(sig,message(c))

def verify(anchor,receipts,forks,anchor_key,custody_key,roster_key,key,c,sig,pin,minimum):
    rows=inventory(forks,anchor_key,c['ledger']);auth(c,sig,key,pin,minimum,rows)
    D.compare_live(anchor,receipts,anchor_key,custody_key,roster_key,c['identity'])
    return dict(rows=rows,atomic=False,authority='HOLD')

def advance(anchor,receipts,forks,anchor_key,custody_key,roster_key,key,prior,prior_sig,prior_pin,prior_rows,c,sig,pin,minimum):
    auth(prior,prior_sig,key,prior_pin,minimum,prior_rows)
    if c['generation']!=prior['generation']+1 or c['previous']!=prior_pin or c['identity']!=prior['identity']:raise ValueError('ancestry or changed receipt identity')
    result=verify(anchor,receipts,forks,anchor_key,custody_key,roster_key,key,c,sig,pin,minimum)
    if not set(prior_rows)<=set(result['rows']):raise ValueError('fork omission')
    return result
