"""G126 read-only recovery observation; no successor adoption. .dlw"""
import importlib.util
from pathlib import Path

def load(n):
    s=importlib.util.spec_from_file_location(n,Path(__file__).with_name(n+'.py')); m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
G=load('g125-gate'); T=G.G.T

def inspect(root,objects,nonces,ref,sig,key,pin,ledger,prior,prior_pin,nonce_prior,nonce_pin):
    rows=T.recover(root,objects,ref,sig,key,pin,ledger)
    inventory=G.T.advance(objects,prior,prior_pin)
    nonces_observed=G.N.advance(nonces,nonce_prior,nonce_pin)
    occupied=(Path(root)/f"{ref['count']:04x}.json").exists()
    return dict(state='UNSIGNED_SUCCESSOR_PRESENT' if occupied else 'UNCOMMITTED_OBJECTS' if inventory['claim']['added'] else 'PREDECESSOR_ONLY',records=len(rows),added=inventory['claim']['added'],nonce_additions=nonces_observed['added'],authority='HOLD')
