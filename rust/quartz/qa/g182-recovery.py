"""G182 single-transition highwater recovery journal; observation only. .dlw"""
import importlib.util,sqlite3,json
from pathlib import Path
from contextlib import closing
s=importlib.util.spec_from_file_location('continuity',Path(__file__).with_name('g179-continuity.py')); T=importlib.util.module_from_spec(s);s.loader.exec_module(T)
encode=T.C.F.encode
MAX_BYTES=4*1024*1024

def connect(path):
    db=sqlite3.connect(path,isolation_level=None,timeout=5);db.execute('PRAGMA synchronous=FULL');return db

def init(path):
    with closing(connect(path)) as db:db.execute('CREATE TABLE successor (slot INTEGER PRIMARY KEY CHECK(slot=1), record BLOB NOT NULL)')

def classify(prior,current):
    old=T.validate(prior);new=T.validate(current)
    if any(n not in new or new[n][1]!=r[1] or (r[2]=='CONSUMED' and new[n]!=r) for n,r in old.items()):raise ValueError('historical reversal')
    return 'PREDECESSOR_ONLY' if prior==current else 'UNANCHORED_ADDITIONS'

def publish(journal,path,ledger,ck,rk,trust,key,minimum,prior,current,hook=lambda _:None):
    if Path(journal).samefile(path):raise ValueError('separate stores')
    with closing(connect(journal)) as db:
        db.execute('BEGIN IMMEDIATE')
        if db.execute('SELECT count(*) FROM successor').fetchone()[0]:raise ValueError('successor retained')
        c,sig,pin=current
        result=T.advance(path,ledger,ck,rk,trust,key,minimum,*prior,c,sig,pin)
        raw=encode(dict(claim=c,signature=sig.hex(),manifest=result['manifest']))
        if len(raw)>MAX_BYTES:raise ValueError('record bound')
        db.execute('INSERT INTO successor VALUES (1,?)',(raw,));hook('inserted');db.commit();hook('committed')

def inspect(journal,path,ledger,ck,rk,trust,key,minimum,prior,expected_successor):
    T.auth(prior[0],prior[1],key,prior[2],ledger,minimum,prior[3])
    with closing(sqlite3.connect(Path(journal).resolve().as_uri()+'?mode=ro',uri=True)) as db:
        row=db.execute('SELECT CASE WHEN length(record)<=4194304 THEN record END FROM successor WHERE slot=1').fetchone()
    live=T.I.snapshot(path,ledger,ck,rk,trust)
    if row is None:return dict(state=classify(prior[3],live),authority='HOLD')
    if type(row[0]) is not bytes:raise ValueError('record bound')
    x=json.loads(row[0]);c=x['claim'];sig=bytes.fromhex(x['signature']);m=x['manifest']
    if set(x)!={'claim','signature','manifest'} or encode(x)!=row[0]:raise ValueError('record schema')
    T.auth(c,sig,key,expected_successor,ledger,minimum,m)
    if c['generation']!=prior[0]['generation']+1 or c['previous']!=prior[2]:raise ValueError('ancestry')
    classify(prior[3],m)
    state=classify(m,live)
    return dict(state='SUCCESSOR_RETAINED' if state=='PREDECESSOR_ONLY' else 'SUCCESSOR_WITH_UNANCHORED_ADDITIONS',authority='HOLD')
