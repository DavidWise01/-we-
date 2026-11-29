"""G150 read-only interrupted highwater recovery. .dlw"""
import importlib.util,json
from pathlib import Path
s=importlib.util.spec_from_file_location('budget',Path(__file__).with_name('g149-budget.py')); B=importlib.util.module_from_spec(s);s.loader.exec_module(B)
H=B.H;G=B.G;R=B.R;U=B.U

def inspect(journal,store,ledger,prior,sig,key,pin,minimum,prior_j,prior_d):
    H.validate(prior)
    if type(minimum) is not int or not 0<=minimum<=H.MAX or prior['generation']<minimum or prior['ledger']!=ledger or H.fingerprint(prior,sig)!=pin:raise ValueError('prior')
    H.Ed25519PublicKey.from_public_bytes(key).verify(sig,H.message(prior))
    if prior_j['ledger']!=ledger or prior_d['ledger']!=ledger or G.C.I.fingerprint(prior_j)!=prior['journal'] or R.digest(b'G145-discovery\0'+R.canonical(prior_d))!=prior['discovery']:raise ValueError('prior roots')
    j=G.C.advance(journal,prior_j,prior['journal'])['manifest'];d=G.D.snapshot(journal,store,ledger)
    new=dict(d['files'])
    if any(new.get(n)!=v for n,v in prior_d['files']) or not set(map(tuple,prior_d['indexes']))<=set(map(tuple,d['indexes'])):raise ValueError('historical omission')
    linked={json.loads(U.read(journal,n,4096))['payload']+'.payload' for n,_,_ in j['files'] if n.endswith('.commit')}
    orphan_j=sorted(n for n,_,_ in j['files'] if n.endswith('.payload') and n not in linked)
    orphan_d=sorted(n for n in new if n.endswith('.payload') and n[:-8] not in {h for _,h in d['indexes']})
    stages=sorted(n for n,_,_ in j['files'] if n.startswith('.g132-'))
    changed=j!=prior_j or d!=prior_d
    state='INCOMPLETE_EVIDENCE' if orphan_j or orphan_d or stages else 'UNSIGNED_ADDITIONS' if changed else 'PREDECESSOR_ONLY'
    return dict(state=state,journal_bytes=sum(n for _,n,_ in j['files']),discovery_bytes=sum(new.values()),orphan_j=orphan_j,orphan_d=orphan_d,staging=stages,authority='HOLD')
