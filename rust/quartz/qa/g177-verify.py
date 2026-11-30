"""G177 historical receipt authentication, never live authority. .dlw"""
import hashlib,json,sqlite3,importlib.util
from pathlib import Path
from contextlib import closing
s=importlib.util.spec_from_file_location('receipt',Path(__file__).with_name('g174-receipt.py')); G=importlib.util.module_from_spec(s);s.loader.exec_module(G)
W=G.W; K=W.K; A=W.A

def verify(raw,expected,key,roster_key,pin,roster_pin,rows,minimum=0,roster_minimum=0):
    if type(raw) is not bytes or len(raw)>G.MAX_BYTES:raise ValueError('receipt bound')
    x=json.loads(raw)
    if type(x) is not dict or set(x)!={'observation','claim','signature','key','roster','roster_signature','roster_key','witnesses','result'} or G.encode(x)!=raw:raise ValueError('canonical schema')
    o=x['observation'];msg=W.message(o);W.message(expected)
    if o!=expected or o['constitution']!=pin or o['roster']!=roster_pin or x['key']!=key.hex() or x['roster_key']!=roster_key.hex():raise ValueError('binding')
    c=x['claim'];sig=bytes.fromhex(x['signature']);a=x['roster'];asig=bytes.fromhex(x['roster_signature'])
    K.auth(c,sig,key,pin,minimum,rows)
    if (c['ledger'],c['generation'])!=(o['ledger'],o['generation']):raise ValueError('claim binding')
    roster=A.verify(a,asig,roster_key,roster_pin,o['ledger'],roster_minimum)['roster']
    if type(x['witnesses']) is not dict or set(x['witnesses'])!={k.hex() for k in roster}:raise ValueError('witness set')
    signatures=[]
    for k in roster:
        v=x['witnesses'][k.hex()];sig=bytes.fromhex(v)
        if len(sig)!=64 or sig.hex()!=v:raise ValueError('signature encoding')
        A.Ed25519PublicKey.from_public_bytes(k).verify(sig,msg);signatures.append(k+sig)
    result=dict(agreement=3,fingerprint=hashlib.sha256(msg+b''.join(signatures)).hexdigest(),fork_records=len(rows),atomic=False,independent_custody='UNVERIFIED',authority='HOLD')
    if G.encode(result)!=G.encode(x['result']):raise ValueError('result mismatch')
    return dict(state='VERIFIED_HISTORICAL',fingerprint=result['fingerprint'],receipt_digest=hashlib.sha256(raw).hexdigest(),authority='HOLD',independent_custody='UNVERIFIED')

def inspect(path,expected,*args,**kwargs):
    W.message(expected)
    with closing(sqlite3.connect(Path(path).resolve().as_uri()+'?mode=ro',uri=True)) as db:
        row=db.execute('SELECT observation, CASE WHEN length(receipt)<=16384 THEN receipt END FROM observations WHERE nonce=?',(expected['challenge'],)).fetchone()
        if row is None or row[0]!=G.encode(expected) or row[1] is None:raise ValueError('missing or mismatched receipt')
        return verify(row[1],expected,*args,**kwargs)
