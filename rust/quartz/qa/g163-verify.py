"""G163 read-only historical receipt reauthentication. .dlw"""
import importlib.util,json,sqlite3
from contextlib import closing
from pathlib import Path
s=importlib.util.spec_from_file_location('admission',Path(__file__).with_name('g162-admission.py')); R=importlib.util.module_from_spec(s);s.loader.exec_module(R)
C=R.C;A=R.A
FIELDS={'observation','custody','signature','key','witnesses','constitution','constitution_sig','constitution_key','fingerprint','authority'}
def decode(x,n):
    if type(x) is not str or len(x)!=2*n:raise ValueError('encoding')
    b=bytes.fromhex(x)
    if b.hex()!=x:raise ValueError('encoding')
    return b

def verify(raw,expected,ledger,custody_key,custody_pin,constitution_key,constitution_pin):
    if type(raw) is not bytes or not 0<len(raw)<=4096:raise ValueError('receipt bound')
    x=json.loads(raw)
    if type(x) is not dict or set(x)!=FIELDS or C.F.encode(x)!=raw or x['authority']!='HOLD':raise ValueError('receipt schema/authority')
    o=x['observation'];R.message(o);R.message(expected)
    if o!=expected or (o['ledger'],o['custody'],o['roster'])!=(ledger,custody_pin,constitution_pin):raise ValueError('observation binding')
    if decode(x['key'],32)!=custody_key or decode(x['constitution_key'],32)!=constitution_key:raise ValueError('trusted keys')
    c=x['custody'];sig=decode(x['signature'],64)
    C.auth(c,sig,custody_key,custody_pin,ledger,0)
    if c['generation']!=o['generation']:raise ValueError('generation')
    a=x['constitution'];asig=decode(x['constitution_sig'],64)
    roster=A.verify(a,asig,constitution_key,constitution_pin,ledger,0)['roster']
    if type(x['witnesses']) is not dict:raise ValueError('witness schema')
    sigs={decode(k,32):decode(v,64) for k,v in x['witnesses'].items()}
    if R.witness(o,roster,sigs)!=x['fingerprint']:raise ValueError('fingerprint')
    return dict(receipt=x,authentication='VERIFIED_HISTORICAL',independent_custody='UNVERIFIED',authority='HOLD')

def inspect(path,expected,ledger,custody_key,custody_pin,constitution_key,constitution_pin):
    R.message(expected)
    with closing(sqlite3.connect(Path(path).resolve().as_uri()+'?mode=ro',uri=True)) as db:
        db.execute('PRAGMA query_only=ON')
        row=db.execute('SELECT length(observation), length(receipt), observation, CASE WHEN length(receipt)<=4096 THEN receipt END FROM challenges162 WHERE nonce=? AND length(observation)<=4096',(expected['challenge'],)).fetchone()
        if row is None or row[1] is None or row[3] is None or row[2]!=C.F.encode(expected):raise ValueError('missing, unconsumed or mismatched receipt')
        return verify(row[3],expected,ledger,custody_key,custody_pin,constitution_key,constitution_pin)
