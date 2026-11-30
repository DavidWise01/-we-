"""G187 authenticated retained successor inventory. .dlw"""
import hashlib, json, sqlite3, importlib.util
from pathlib import Path
from contextlib import closing
s=importlib.util.spec_from_file_location('recovery',Path(__file__).with_name('g182-recovery.py')); X=importlib.util.module_from_spec(s);s.loader.exec_module(X)
T=X.T; encode=X.encode
MAX_ROWS=128; MAX_BYTES=8*1024*1024

def record(prior,current,key,ledger):
    for c,sig,pin,m in (prior,current):T.auth(c,sig,key,pin,ledger,0,m)
    a,_,p,m=prior;b,_,_,n=current
    if b['generation']!=a['generation']+1 or b['previous']!=p:raise ValueError('ancestry')
    X.classify(m,n)
    return [[c,sig.hex(),pin,m] for c,sig,pin,m in (prior,current)]

def init(path):
    with closing(X.connect(path)) as db:db.execute('CREATE TABLE heads (digest TEXT PRIMARY KEY, record BLOB NOT NULL)')

def scan(db,key,ledger):
    rows=[]
    for digest,raw in db.execute('SELECT digest, CASE WHEN length(record)<=8388608 THEN record END FROM heads ORDER BY digest LIMIT 129'):
        if len(rows)>=MAX_ROWS or type(raw) is not bytes or hashlib.sha256(raw).hexdigest()!=digest:raise ValueError('record bound or digest')
        a,b=[(c,bytes.fromhex(s),p,m) for c,s,p,m in json.loads(raw)]
        if encode(record(a,b,key,ledger))!=raw:raise ValueError('canonical record')
        rows.append([digest,b[0]['generation'],b[0]['previous'],b[2]])
    return rows

def retain(path,prior,current,key,ledger):
    raw=encode(record(prior,current,key,ledger));digest=hashlib.sha256(raw).hexdigest()
    if len(raw)>MAX_BYTES:raise ValueError('record bound')
    with closing(X.connect(path)) as db:
        db.execute('BEGIN IMMEDIATE');rows=scan(db,key,ledger)
        added=digest not in {r[0] for r in rows}
        if added:
            if len(rows)>=MAX_ROWS:raise ValueError('capacity')
            db.execute('INSERT INTO heads VALUES (?,?)',(digest,raw))
        rows=scan(db,key,ledger);db.commit()
    return dict(added=added,rows=rows,authority='HOLD')

def snapshot(path,key,ledger):
    with closing(sqlite3.connect(Path(path).resolve().as_uri()+'?mode=ro',uri=True)) as db:
        db.execute('BEGIN');return dict(ledger=ledger,rows=scan(db,key,ledger))

def fingerprint(m):return hashlib.sha256(b'G187\0'+encode(m)).hexdigest()

def verify(path,key,ledger,pin):
    m=snapshot(path,key,ledger)
    if fingerprint(m)!=pin:raise ValueError('inventory mismatch')
    return dict(manifest=m,authority='HOLD')
