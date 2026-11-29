"""G142 read-only custody recovery under retained predecessor pins. .dlw"""
import importlib.util
from pathlib import Path
s=importlib.util.spec_from_file_location('gate',Path(__file__).with_name('g141-gate.py')); G=importlib.util.module_from_spec(s);s.loader.exec_module(G)
def inspect(journal,store,ledger,prior,prior_pin,claim,sig,key,pin):
    from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PublicKey
    if prior['ledger']!=ledger or claim['ledger']!=ledger or G.D.fingerprint(claim,sig)!=pin:raise ValueError('pin/ledger')
    Ed25519PublicKey.from_public_bytes(key).verify(sig,G.D.message(claim))
    transition=G.C.advance(journal,prior,prior_pin)
    current=G.D.snapshot(journal,store,ledger)
    old=dict(claim['files']); new=dict(current['files'])
    if any(new.get(n)!=v for n,v in old.items()) or not set(map(tuple,claim['indexes']))<=set(map(tuple,current['indexes'])):raise ValueError('historical omission')
    added=sorted(set(new)-set(old)); linked={h+'.payload' for _,h in current['indexes']}
    orphan=sorted(n for n in new if n.endswith('.payload') and n not in linked)
    return dict(state='PAYLOAD_ONLY' if orphan else 'UNCOMMITTED_ADDITIONS' if added or transition['claim']['added'] else 'PREDECESSOR_ONLY',added=added,unindexed=orphan,authority='HOLD')
