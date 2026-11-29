"""G146 exact signed successor and historical evidence continuity. .dlw"""
import importlib.util
from pathlib import Path
s=importlib.util.spec_from_file_location('highwater',Path(__file__).with_name('g145-highwater.py')); H=importlib.util.module_from_spec(s);s.loader.exec_module(H)
G=H.G

def verify(journal,store,ledger,prior,prior_sig,prior_pin,prior_j,prior_d,current,sig,pin,key,minimum):
    H.validate(prior);H.validate(current)
    if type(minimum) is not int or not 0<=minimum<=H.MAX or prior['generation']<minimum or prior['ledger']!=ledger:raise ValueError('prior highwater')
    if type(key) is not bytes or len(key)!=32 or H.fingerprint(prior,prior_sig)!=prior_pin:raise ValueError('prior pin/key')
    H.Ed25519PublicKey.from_public_bytes(key).verify(prior_sig,H.message(prior))
    if current['generation']!=prior['generation']+1 or current['previous']!=prior_pin or current['ledger']!=ledger:raise ValueError('successor ancestry')
    if prior_j['ledger']!=ledger or prior_d['ledger']!=ledger or G.C.I.fingerprint(prior_j)!=prior['journal'] or G.U.R.digest(b'G145-discovery\0'+G.U.R.canonical(prior_d))!=prior['discovery']:raise ValueError('prior roots')
    transition=G.C.advance(journal,prior_j,prior['journal']); d=G.D.snapshot(journal,store,ledger)
    old=dict(prior_d['files']);new=dict(d['files'])
    if any(new.get(n)!=v for n,v in old.items()) or not set(map(tuple,prior_d['indexes']))<=set(map(tuple,d['indexes'])):raise ValueError('historical discovery omission')
    if transition['claim']['current']!=current['journal'] or G.U.R.digest(b'G145-discovery\0'+G.U.R.canonical(d))!=current['discovery']:raise ValueError('successor roots')
    H.verify(journal,store,ledger,current,sig,key,pin,minimum)
    return dict(checkpoint=current,journal_added=transition['claim']['added'],discovery_added=sorted(set(new)-set(old)),authority='HOLD')
