"""G181 pinned admission within a single observation writer transaction. .dlw"""
import importlib.util
from pathlib import Path
from contextlib import closing
s=importlib.util.spec_from_file_location('trust',Path(__file__).with_name('g180-trust.py')); U=importlib.util.module_from_spec(s);s.loader.exec_module(U)
G=U.T.I.G; W=G.W

def consume(db,anchor,receipts,forks,anchor_key,custody_key,root_key,pin,minimum,envelope,constitution,roster,highwater,rows,o,signatures):
    W.message(o)
    if any(Path(db).samefile(p) for p in (anchor,receipts,forks)):raise ValueError('separate stores')
    e,es=envelope; c,cs=constitution; a,asig=roster
    with closing(G.connect(db)) as conn:
        conn.execute('BEGIN IMMEDIATE')
        verified=U.verify(db,e,es,root_key,pin,o['ledger'],minimum,constitution,roster,highwater,rows)
        ck,rk=[bytes.fromhex(e[n]['key']) for n in ('constitution','roster')]
        cp,rp=[e[n]['pin'] for n in ('constitution','roster')]
        row=conn.execute('SELECT observation,receipt IS NOT NULL FROM observations WHERE nonce=?',(o['challenge'],)).fetchone()
        if row!=(G.encode(o),0):raise ValueError('unknown, changed or consumed challenge')
        result=W.verify(anchor,receipts,forks,anchor_key,custody_key,rk,ck,c,cs,cp,c['generation'],(a,asig,rk,rp,a['generation']),o,o,signatures)
        raw=G.encode(dict(observation=o,claim=c,signature=cs.hex(),key=ck.hex(),roster=a,roster_signature=asig.hex(),roster_key=rk.hex(),witnesses={k.hex():v.hex() for k,v in signatures.items()},result=result))
        if len(raw)>G.MAX_BYTES:raise ValueError('receipt bound')
        historical=U.T.I.J.verify(raw,o,ck,rk,cp,rp,rows,c['generation'],a['generation'])
        conn.execute('UPDATE observations SET receipt=? WHERE nonce=?',(raw,o['challenge']))
        conn.commit()
        return dict(prior_inventory=U.T.I.fingerprint(verified['manifest']),receipt_digest=historical['receipt_digest'],state='CONSUMED',authority='HOLD',next_anchor='REQUIRED')
