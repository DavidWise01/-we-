"""G166 local transactional signed highwater history. .dlw"""
import importlib.util,sqlite3,json
from pathlib import Path
from contextlib import closing
s=importlib.util.spec_from_file_location('continuity',Path(__file__).with_name('g165-continuity.py')); Q=importlib.util.module_from_spec(s);s.loader.exec_module(Q)
C=Q.C

def connect(path):
    db=sqlite3.connect(path,isolation_level=None,timeout=5)
    db.execute('PRAGMA synchronous=FULL');return db

def read(db,key,ledger,genesis,minimum):
    prior=None
    for n,raw in db.execute('SELECT generation, record FROM anchors ORDER BY generation LIMIT 8193'):
        if n>=8192 or type(raw) is not bytes or len(raw)>4*1024*1024:raise ValueError('bound')
        x=json.loads(raw)
        if C.F.encode(x)!=raw:raise ValueError('encoding')
        c=x['claim'];sig=bytes.fromhex(x['signature']);m=x['manifest'];pin=Q.fingerprint(c,sig)
        Q.auth(c,sig,key,pin,ledger,0,m)
        if n!=c['generation']:raise ValueError('generation')
        if prior is None:
            if n!=0 or pin!=genesis:raise ValueError('genesis')
        else:
            if n!=prior[0]['generation']+1 or c['previous']!=prior[2]:raise ValueError('ancestry')
            old=Q.validate(prior[3]);new=Q.validate(m)
            if any(k not in new or new[k][1]!=r[1] or (r[2]=='CONSUMED' and new[k]!=r) for k,r in old.items()):raise ValueError('reversal')
        prior=(c,sig,pin,m)
    if prior is None or prior[0]['generation']<minimum:raise ValueError('highwater')
    return prior

def append(db,c,sig,m):
    raw=C.F.encode(dict(claim=c,signature=sig.hex(),manifest=m))
    if c['generation']>=8192 or len(raw)>4*1024*1024:raise ValueError('bound')
    db.execute('INSERT INTO anchors VALUES (?,?)',(c['generation'],raw))

def init(path,c,sig,m,key,ledger,genesis):
    Q.auth(c,sig,key,genesis,ledger,0,m)
    if c['generation']!=0:raise ValueError('genesis')
    with closing(connect(path)) as db:
        db.execute('BEGIN IMMEDIATE');db.execute('CREATE TABLE anchors (generation INTEGER PRIMARY KEY, record BLOB NOT NULL)');append(db,c,sig,m);db.commit()

def publish(path,receipts,ledger,custody_key,constitution_key,key,genesis,minimum,c,sig,pin,hook=lambda _:None):
    if Path(path).resolve()==Path(receipts).resolve():raise ValueError('separate stores')
    with closing(connect(path)) as db:
        db.execute('BEGIN IMMEDIATE');p=read(db,key,ledger,genesis,minimum);hook('before')
        result=Q.advance(receipts,ledger,custody_key,constitution_key,key,minimum,*p,c,sig,pin);hook('verified')
        append(db,c,sig,result['manifest']);hook('inserted');db.commit();hook('committed')
        return dict(pin=pin,authority='HOLD')

def recover(path,key,ledger,genesis,minimum):
    with closing(sqlite3.connect(Path(path).resolve().as_uri()+'?mode=ro',uri=True)) as db:
        db.execute('BEGIN');c,sig,pin,m=read(db,key,ledger,genesis,minimum)
        return dict(generation=c['generation'],pin=pin,manifest=m,authority='HOLD')
