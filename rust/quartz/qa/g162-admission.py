"""G162 constitution-bound witness receipts; local observation only. .dlw"""
import sqlite3,json,hashlib
from contextlib import closing
from pathlib import Path
import importlib.util
s=importlib.util.spec_from_file_location('custody',Path(__file__).with_name('g156-custody.py')); C=importlib.util.module_from_spec(s);s.loader.exec_module(C)
W=C.load('g157-witness'); A=C.load('g161-roster')

def message(o):
    if type(o) is not dict or set(o)!={'ledger','generation','custody','roster','challenge'} or not A.hex64(o['roster']) or o['roster']==A.ZERO:raise ValueError('observation schema')
    W.message({k:v for k,v in o.items() if k!='roster'})
    return b'G162\0'+C.F.encode(o)

def authorized(o,constitution,ledger):
    a,asig,ak,ap,am=constitution
    if o['roster']!=ap:raise ValueError('roster binding')
    return A.verify(a,asig,ak,ap,ledger,am)['roster']

def witness(o,roster,signatures):
    msg=message(o)
    if type(signatures) is not dict or set(signatures)!=set(roster):raise ValueError('witness set')
    for k in roster:
        if type(signatures[k]) is not bytes or len(signatures[k])!=64:raise ValueError('signature')
        A.Ed25519PublicKey.from_public_bytes(k).verify(signatures[k],msg)
    return hashlib.sha256(msg+b''.join(k+signatures[k] for k in sorted(roster))).hexdigest()

def connect(path):
    db=sqlite3.connect(path,timeout=5,isolation_level=None)
    db.execute('PRAGMA synchronous=FULL')
    db.execute('PRAGMA foreign_keys=ON')
    return db

def init(path):
    with closing(connect(path)) as db:
        db.execute('CREATE TABLE IF NOT EXISTS challenges162 (nonce TEXT PRIMARY KEY, observation BLOB NOT NULL, receipt BLOB)')

def issue(path,ledger,generation,custody,constitution):
    c=dict(ledger=ledger,generation=generation,custody=custody,roster=constitution[3],challenge=W.challenge())
    message(c);authorized(c,constitution,ledger)
    with closing(connect(path)) as db:
        db.execute('BEGIN IMMEDIATE')
        if db.execute('SELECT count(*) FROM challenges162').fetchone()[0]>=8192:raise ValueError('challenge capacity')
        db.execute('INSERT INTO challenges162 VALUES (?,?,NULL)',(c['challenge'],C.F.encode(c)))
        db.commit()
    return c

def consume(path,observation,constitution,signatures,journal,store,forks,ledger,c,sig,key,pin,minimum,temporal,policy,hook=lambda _:None):
    message(observation)
    with closing(connect(path)) as db:
        db.execute('BEGIN IMMEDIATE')
        row=db.execute('SELECT observation,receipt FROM challenges162 WHERE nonce=?',(observation['challenge'],)).fetchone()
        if row is None or row[0]!=C.F.encode(observation) or row[1] is not None:raise ValueError('unknown, mismatched or consumed challenge')
        if (observation['ledger'],observation['generation'],observation['custody'])!=(ledger,c['generation'],pin):raise ValueError('custody binding')
        C.verify(journal,store,forks,ledger,c,sig,key,pin,minimum,temporal,policy)
        roster=authorized(observation,constitution,ledger);fp=witness(observation,roster,signatures);hook('verified')
        receipt=C.F.encode(dict(observation=observation,custody=c,signature=sig.hex(),key=key.hex(),witnesses={k.hex():signatures[k].hex() for k in sorted(roster)},constitution=constitution[0],constitution_sig=constitution[1].hex(),constitution_key=constitution[2].hex(),fingerprint=fp,authority='HOLD'))
        if len(receipt)>4096:raise ValueError('receipt capacity')
        db.execute('UPDATE challenges162 SET receipt=? WHERE nonce=?',(receipt,observation['challenge']));hook('updated')
        db.commit();hook('committed')
        return json.loads(receipt)

def inspect(path,nonce):
    with closing(connect(path)) as db:
        row=db.execute('SELECT observation,receipt FROM challenges162 WHERE nonce=?',(nonce,)).fetchone()
        if row is None:return dict(state='UNKNOWN',authority='HOLD')
        return dict(state='ISSUED' if row[1] is None else 'CONSUMED',receipt=None if row[1] is None else json.loads(row[1]),authority='HOLD')
