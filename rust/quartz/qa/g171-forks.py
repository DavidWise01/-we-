"""G171 authenticated competing inventory claims; historical evidence only. .dlw"""
import importlib.util, sqlite3, json, hashlib
from pathlib import Path
from contextlib import closing
s=importlib.util.spec_from_file_location('continuity',Path(__file__).with_name('g165-continuity.py')); Q=importlib.util.module_from_spec(s);s.loader.exec_module(Q)
encode=Q.C.F.encode
MAX_ROWS=128; MAX_BYTES=8*1024*1024

def record(prior,current,key,ledger):
    for c,sig,pin,m in (prior,current):Q.auth(c,sig,key,pin,ledger,0,m)
    a,_,p,m=prior;b,_,_,n=current
    if b['generation']!=a['generation']+1 or b['previous']!=p:raise ValueError('ancestry')
    old=Q.validate(m);new=Q.validate(n)
    if any(k not in new or new[k][1]!=r[1] or (r[2]=='CONSUMED' and new[k]!=r) for k,r in old.items()):raise ValueError('reversal')
    return [ [c,sig.hex(),pin,m] for c,sig,pin,m in (prior,current)]

def init(path):
    with closing(sqlite3.connect(path)) as db:
        db.execute('CREATE TABLE forks (digest TEXT PRIMARY KEY, record BLOB NOT NULL)');db.commit()

def scan(db,key,ledger):
    rows=[]
    for digest,raw in db.execute('SELECT digest, CASE WHEN length(record)<=8388608 THEN record END FROM forks ORDER BY digest LIMIT 129'):
        if len(rows)>=MAX_ROWS or type(raw) is not bytes or hashlib.sha256(raw).hexdigest()!=digest:raise ValueError('record bound/digest')
        x=json.loads(raw)
        a,b=[(c,bytes.fromhex(s),p,m) for c,s,p,m in x]
        if encode(record(a,b,key,ledger))!=raw:raise ValueError('canonical record')
        rows.append((digest,b[0]['generation'],b[0]['previous'],b[2]))
    return rows

def observe(path,prior,current,key,ledger):
    raw=encode(record(prior,current,key,ledger));digest=hashlib.sha256(raw).hexdigest()
    if len(raw)>MAX_BYTES:raise ValueError('record bound')
    with closing(sqlite3.connect(path,isolation_level=None)) as db:
        db.execute('PRAGMA synchronous=FULL');db.execute('BEGIN IMMEDIATE');rows=scan(db,key,ledger)
        added=digest not in {r[0] for r in rows}
        if added:
            if len(rows)>=MAX_ROWS:raise ValueError('capacity')
            db.execute('INSERT INTO forks VALUES (?,?)',(digest,raw))
        rows=scan(db,key,ledger);db.commit()
        branches=sorted({r[3] for r in rows if r[1:3]==(current[0]['generation'],current[0]['previous'])})
        return dict(branches=branches,state='FORK' if len(branches)>1 else 'SINGLE',added=added,authority='HOLD')
