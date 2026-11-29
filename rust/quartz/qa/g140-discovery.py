"""G140 signed competing inventory, observation only. .dlw"""
import re,json,importlib.util
from pathlib import Path
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PublicKey
s=importlib.util.spec_from_file_location('retain',Path(__file__).with_name('g139-retain.py')); R=importlib.util.module_from_spec(s);s.loader.exec_module(R);U=R.U

def hex64(x):return isinstance(x,str) and re.fullmatch('[0-9a-f]{64}',x) is not None
def snapshot(journal,store,ledger):
    if not hex64(ledger) or ledger=='0'*64:raise ValueError('ledger')
    rows={};indexes=[];total=0
    for p in Path(store).iterdir():
        if len(rows)>=8192 or not re.fullmatch(r'[0-9a-f]{64}\.(index|payload)',p.name):raise ValueError('entry')
        raw=U.read(store,p.name,4096 if p.suffix=='.index' else U.MAX_PAYLOAD)
        total+=len(raw)
        if total>512*1024**2 or U.R.digest(raw)!=p.stem:raise ValueError('capacity/address')
        rows[p.name]=len(raw)
        if p.suffix=='.index':
            e=json.loads(raw)
            if type(e) is not dict or set(e)!={'kind','ledger','slot','winner','candidate','payload','authority'} or e['kind']!='G139_COMPETING' or e['ledger']!=ledger or e['authority']!='HOLD' or not all(hex64(e[k]) for k in ('slot','winner','candidate','payload')) or U.R.canonical(e)!=raw:raise ValueError('index')
            marker=U.read(journal,e['slot']+'.commit',4096);m=json.loads(marker)
            if U.R.digest(marker)!=e['winner'] or m.get('slot')!=e['slot'] or m.get('candidate')==e['candidate']:raise ValueError('winner')
            indexes.append([p.stem,e['payload']])
    if any(h+'.payload' not in rows for _,h in indexes):raise ValueError('missing payload')
    return dict(ledger=ledger,files=sorted([n,v] for n,v in rows.items()),indexes=sorted(indexes))
def message(c):return b'G140\0'+U.R.canonical(c)
def fingerprint(c,sig):return U.R.digest(message(c)+sig)
def verify(journal,store,ledger,claim,sig,key,pin):
    if type(sig) is not bytes or len(sig)!=64 or type(key) is not bytes or len(key)!=32 or fingerprint(claim,sig)!=pin:raise ValueError('pin')
    Ed25519PublicKey.from_public_bytes(key).verify(sig,message(claim))
    if snapshot(journal,store,ledger)!=claim:raise ValueError('inventory mismatch')
    return dict(manifest=claim,authority='HOLD')
