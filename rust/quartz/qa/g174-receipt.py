"""G174 persistent single-use constitution witness observation. .dlw"""
import sqlite3,secrets,json,importlib.util
from pathlib import Path
from contextlib import closing
s=importlib.util.spec_from_file_location('witness',Path(__file__).with_name('g173-witness.py')); W=importlib.util.module_from_spec(s);s.loader.exec_module(W)
encode=W.K.F.encode
MAX_ROWS=8192; MAX_BYTES=16384

def connect(path):
    db=sqlite3.connect(path,isolation_level=None,timeout=5);db.execute('PRAGMA synchronous=FULL');return db

def init(path):
    with closing(connect(path)) as db:
        db.execute('CREATE TABLE observations (nonce TEXT PRIMARY KEY, observation BLOB NOT NULL, receipt BLOB)')

def issue(path,ledger,generation,constitution,roster):
    o=dict(ledger=ledger,generation=generation,constitution=constitution,roster=roster,challenge=secrets.token_hex(32));W.message(o)
    with closing(connect(path)) as db:
        db.execute('BEGIN IMMEDIATE')
        if db.execute('SELECT count(*) FROM observations').fetchone()[0]>=MAX_ROWS:raise ValueError('capacity')
        db.execute('INSERT INTO observations VALUES (?,?,NULL)',(o['challenge'],encode(o)));db.commit()
    return o

def consume(path,anchor,receipts,forks,anchor_key,custody_key,roster_key,key,c,sig,pin,minimum,constitution,o,signatures,hook=lambda _:None):
    W.message(o)
    if any(Path(path).samefile(p) for p in (anchor,receipts,forks)):raise ValueError('separate stores')
    with closing(connect(path)) as db:
        db.execute('BEGIN IMMEDIATE');row=db.execute('SELECT observation, receipt IS NOT NULL FROM observations WHERE nonce=?',(o['challenge'],)).fetchone()
        if row is None or row!=(encode(o),0):raise ValueError('unknown, changed or consumed challenge')
        hook('before');result=W.verify(anchor,receipts,forks,anchor_key,custody_key,roster_key,key,c,sig,pin,minimum,constitution,o,o,signatures);hook('verified')
        a,asig,ak,ap,am=constitution
        raw=encode(dict(observation=o,claim=c,signature=sig.hex(),key=key.hex(),roster=a,roster_signature=asig.hex(),roster_key=ak.hex(),witnesses={k.hex():v.hex() for k,v in signatures.items()},result=result))
        if len(raw)>MAX_BYTES:raise ValueError('receipt bound')
        db.execute('UPDATE observations SET receipt=? WHERE nonce=?',(raw,o['challenge']));hook('inserted');db.commit();hook('committed');return result

def inspect(path,nonce):
    with closing(sqlite3.connect(Path(path).resolve().as_uri()+'?mode=ro',uri=True)) as db:
        row=db.execute('SELECT receipt IS NOT NULL, CASE WHEN length(receipt)<=16384 THEN receipt END FROM observations WHERE nonce=?',(nonce,)).fetchone()
        if row is None:raise ValueError('unknown challenge')
        if row[0] and row[1] is None:raise ValueError('receipt bound')
        return dict(state='CONSUMED' if row[0] else 'ISSUED',receipt=json.loads(row[1]) if row[0] else None,authenticated=False,authority='HOLD')
