"""G141 custody gate using frozen writers and an outer cooperative lock. .dlw"""
import importlib.util
from pathlib import Path

def load(n):
    s=importlib.util.spec_from_file_location(n,Path(__file__).with_name(n+'.py'));m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
C=load('g138-continuity');D=load('g140-discovery');U=D.U

def admit(outer,outer_identity,lockroot,identity,paths,journal,store,before,delta,ledger,inventory,pin,prior,prior_pin,claim,sig,key,discovery_pin):
    if len(paths)!=3 or len({Path(p).resolve() for p in [*paths,outer,lockroot,journal,store]})!=7:raise ValueError('distinct roots')
    with U.R.P.L.transaction(outer,outer_identity):
        if prior['ledger']!=ledger:raise ValueError('ledger')
        C.I.verify(journal,ledger,prior_pin)
        transition=C.advance(journal,prior,prior_pin)
        D.verify(journal,store,ledger,claim,sig,key,discovery_pin)
        c=U.R.claim(before,delta,ledger,inventory)
        if U.R.fingerprint(c)!=pin:raise ValueError('candidate pin')
        slot=U.R.digest(b'G132-base\0'+U.R.canonical([ledger,c['base']]))
        markers={n:h for n,_,h in transition['manifest']['files'] if n.endswith('.commit')}
        if slot+'.commit' in markers:
            result=D.R.retain(lockroot,identity,paths,journal,store,before,delta,ledger,inventory,pin,markers[slot+'.commit'])
        else:
            result=U.publish(lockroot,identity,paths,journal,before,delta,ledger,inventory,pin)
        return dict(result=result,journal_candidate=C.advance(journal,prior,prior_pin),discovery_candidate=D.snapshot(journal,store,ledger),authority='HOLD')
