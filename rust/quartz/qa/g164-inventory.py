"""G164 read-only receipt inventory; externally pinned, not freshness proof. .dlw"""
import hashlib,json,sqlite3,importlib.util
from pathlib import Path
from contextlib import closing
s=importlib.util.spec_from_file_location('verify',Path(__file__).with_name('g163-verify.py')); V=importlib.util.module_from_spec(s);s.loader.exec_module(V)
R=V.R; A=V.A; C=V.C
MAX_ROWS=8192; MAX_BYTES=4096

def snapshot(path,ledger,custody_key,constitution_key):
    if not A.hex64(ledger) or ledger==A.ZERO:raise ValueError('ledger')
    rows=[]
    with closing(sqlite3.connect(Path(path).resolve().as_uri()+'?mode=ro',uri=True)) as db:
        db.execute('PRAGMA query_only=ON');db.execute('BEGIN')
        for nonce,obs,raw,consumed in db.execute('SELECT nonce, CASE WHEN length(observation)<=4096 THEN observation END, CASE WHEN length(receipt)<=4096 THEN receipt END, receipt IS NOT NULL FROM challenges162 ORDER BY nonce LIMIT 8193'):
            if len(rows)>=MAX_ROWS or not A.hex64(nonce) or type(obs) is not bytes or not 0<len(obs)<=MAX_BYTES:raise ValueError('inventory bound')
            o=json.loads(obs);R.message(o)
            if C.F.encode(o)!=obs or o['challenge']!=nonce or o['ledger']!=ledger:raise ValueError('observation binding')
            if consumed:
                if type(raw) is not bytes:raise ValueError('receipt bound')
                V.verify(raw,o,ledger,custody_key,o['custody'],constitution_key,o['roster'])
            rows.append([nonce,hashlib.sha256(obs).hexdigest(),'CONSUMED' if consumed else 'ISSUED',hashlib.sha256(raw).hexdigest() if consumed else None])
    return dict(ledger=ledger,rows=rows)

def fingerprint(m):return hashlib.sha256(b'G164\0'+C.F.encode(m)).hexdigest()
def verify(path,ledger,custody_key,constitution_key,pin):
    m=snapshot(path,ledger,custody_key,constitution_key)
    if fingerprint(m)!=pin:raise ValueError('inventory mismatch')
    return dict(manifest=m,authority='HOLD')
