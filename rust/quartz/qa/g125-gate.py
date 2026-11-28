"""G125 completeness preflight for cooperative admission; no promotion. .dlw"""
import importlib.util
from pathlib import Path

def load(n):
    s=importlib.util.spec_from_file_location(n,Path(__file__).with_name(n+'.py')); m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
I=load('g121-manifest'); T=load('g122-transition'); D=load('g123-discovery'); N=load('g124-highwater'); G=load('g117-gate')

def preflight(objects,nonces,ledger,prior,prior_pin,claim,sig,key,pin,nonce_prior,nonce_pin):
    if prior['ledger']!=ledger or nonce_prior['ledger']!=ledger:raise ValueError('ledger mismatch')
    I.verify(objects,ledger,claim['inventory'])
    transition=T.advance(objects,prior,prior_pin)
    if transition['claim']['current']!=claim['inventory']:raise ValueError('inventory mismatch')
    discovery=D.verify(objects,ledger,claim,sig,key,pin)
    highwater=N.advance(nonces,nonce_prior,nonce_pin)
    return dict(transition=transition,discovery=discovery,highwater=highwater,authority='HOLD')

def ingest(*args,nonces,prior,prior_pin,claim,discovery_sig,discovery_key,discovery_pin,nonce_prior,nonce_pin,**kwargs):
    objects=args[4]; ledger=args[9]
    evidence=preflight(objects,nonces,ledger,prior,prior_pin,claim,discovery_sig,discovery_key,discovery_pin,nonce_prior,nonce_pin)
    result=G.ingest(*args,**kwargs)
    # These are observations, not signed successor commitments.
    return dict(result=result,preflight=evidence,inventory_candidate=T.advance(objects,evidence['transition']['manifest'],evidence['transition']['claim']['current']),authority='HOLD')
