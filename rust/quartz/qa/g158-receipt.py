"""G158 transactional witness receipts; local observation only. .dlw"""
import sqlite3,json
from contextlib import closing
from pathlib import Path
import importlib.util
s=importlib.util.spec_from_file_location('custody',Path(__file__).with_name('g156-custody.py')); C=importlib.util.module_from_spec(s);s.loader.exec_module(C)
W=C.load('g157-witness')

def connect(path):
    db=sqlite3.connect(path,timeout=5,isolation_level=None)
    db.execute('PRAGMA synchronous=FULL')
    db.execute('PRAGMA foreign_keys=ON')
    return db

def init(path):
    with closing(connect(path)) as db:
        db.execute('CREATE TABLE IF NOT EXISTS challenges (nonce TEXT PRIMARY KEY, observation BLOB NOT NULL, receipt BLOB)')

def issue(path,ledger,generation,custody):
    c=dict(ledger=ledger,generation=generation,custody=custody,challenge=W.challenge())
    W.message(c)
    with closing(connect(path)) as db:
        db.execute('BEGIN IMMEDIATE')
        if db.execute('SELECT count(*) FROM challenges').fetchone()[0]>=8192:raise ValueError('challenge capacity')
        db.execute('INSERT INTO challenges VALUES (?,?,NULL)',(c['challenge'],C.F.encode(c)))
        db.commit()
    return c

def consume(path,observation,roster,signatures,journal,store,forks,ledger,c,sig,key,pin,minimum,temporal,policy,hook=lambda _:None):
    W.message(observation)
    with closing(connect(path)) as db:
        db.execute('BEGIN IMMEDIATE')
        row=db.execute('SELECT observation,receipt FROM challenges WHERE nonce=?',(observation['challenge'],)).fetchone()
        if row is None or row[0]!=C.F.encode(observation) or row[1] is not None:raise ValueError('unknown, mismatched or consumed challenge')
        if (observation['ledger'],observation['generation'],observation['custody'])!=(ledger,c['generation'],pin):raise ValueError('custody binding')
        C.verify(journal,store,forks,ledger,c,sig,key,pin,minimum,temporal,policy)
        w=W.verify(observation,json.loads(row[0]),roster,signatures);hook('verified')
        receipt=C.F.encode(dict(observation=observation,custody=c,signature=sig.hex(),key=key.hex(),witnesses={k.hex():signatures[k].hex() for k in sorted(roster)},fingerprint=w['fingerprint'],authority='HOLD'))
        if len(receipt)>4096:raise ValueError('receipt capacity')
        db.execute('UPDATE challenges SET receipt=? WHERE nonce=?',(receipt,observation['challenge']));hook('updated')
        db.commit();hook('committed')
        return json.loads(receipt)

def inspect(path,nonce):
    with closing(connect(path)) as db:
        row=db.execute('SELECT observation,receipt FROM challenges WHERE nonce=?',(nonce,)).fetchone()
        if row is None:return dict(state='UNKNOWN',authority='HOLD')
        return dict(state='ISSUED' if row[1] is None else 'CONSUMED',receipt=None if row[1] is None else json.loads(row[1]),authority='HOLD')
