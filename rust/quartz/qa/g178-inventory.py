"""G178 bounded historical observation inventory. .dlw"""
import hashlib,json,sqlite3,importlib.util
from pathlib import Path
from contextlib import closing
s=importlib.util.spec_from_file_location('historical',Path(__file__).with_name('g177-verify.py')); J=importlib.util.module_from_spec(s);s.loader.exec_module(J)
G=J.G

def snapshot(path,ledger,key,roster_key,trust):
    rows=[]
    with closing(sqlite3.connect(Path(path).resolve().as_uri()+'?mode=ro',uri=True)) as db:
        db.execute('BEGIN')
        for nonce,raw,used,receipt in db.execute('SELECT nonce, CASE WHEN length(observation)<=4096 THEN observation END, receipt IS NOT NULL, CASE WHEN length(receipt)<=16384 THEN receipt END FROM observations ORDER BY nonce LIMIT 8193'):
            if len(rows)>=8192 or type(raw) is not bytes:raise ValueError('observation bound')
            o=json.loads(raw);J.W.message(o)
            if o['ledger']!=ledger or o['challenge']!=nonce or G.encode(o)!=raw:raise ValueError('observation binding')
            pair=(o['constitution'],o['roster'])
            if pair not in trust:raise ValueError('untrusted anchor pair')
            manifest,minimum,roster_minimum=trust[pair]
            digest=None
            if used:
                v=J.verify(receipt,o,key,roster_key,*pair,manifest,minimum,roster_minimum);digest=v['receipt_digest']
            rows.append([nonce,hashlib.sha256(raw).hexdigest(),'CONSUMED' if used else 'ISSUED',digest])
    return dict(ledger=ledger,rows=rows)

def fingerprint(manifest):
    return hashlib.sha256(b'G178\0'+G.encode(manifest)).hexdigest()

def verify(path,ledger,key,roster_key,trust,pin):
    m=snapshot(path,ledger,key,roster_key,trust)
    if fingerprint(m)!=pin:raise ValueError('inventory mismatch')
    return dict(manifest=m,authority='HOLD',state='VERIFIED_HISTORICAL')
