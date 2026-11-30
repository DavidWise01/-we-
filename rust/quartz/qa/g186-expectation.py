"""G186 signed retention expectation with monotonic promotion. .dlw"""
import hashlib,importlib.util
from pathlib import Path
s=importlib.util.spec_from_file_location('head',Path(__file__).with_name('g185-head.py')); Y=importlib.util.module_from_spec(s);s.loader.exec_module(Y)
A=Y.X.T.A; encode=Y.X.encode

def message(e):
    if type(e) is not dict or set(e)!={'ledger','generation','previous','predecessor','successor','required'}:raise ValueError('schema')
    if any(not A.hex64(e[k]) or e[k]==A.ZERO for k in ('ledger','predecessor','successor')) or not A.hex64(e['previous']):raise ValueError('digest')
    n=e['generation']
    if type(n) is not int or not 0<=n<=A.MAX or (n==0)!=(e['previous']==A.ZERO) or type(e['required']) is not bool:raise ValueError('expectation')
    return b'G186\0'+encode(e)

def fingerprint(e,sig):
    if type(sig) is not bytes or len(sig)!=64:raise ValueError('signature')
    return hashlib.sha256(message(e)+sig).hexdigest()

def auth(e,sig,key,pin,ledger,minimum):
    if type(minimum) is not int or not 0<=minimum<=A.MAX or fingerprint(e,sig)!=pin or e['ledger']!=ledger or e['generation']<minimum:raise ValueError('anchor')
    if type(key) is not bytes or len(key)!=32:raise ValueError('key')
    A.Ed25519PublicKey.from_public_bytes(key).verify(sig,message(e))

def inspect(journal,path,ledger,ck,rk,trust,key,minimum,prior,e,sig,root,pin,epoch_minimum):
    auth(e,sig,root,pin,ledger,epoch_minimum)
    if e['predecessor']!=prior[2]:raise ValueError('predecessor binding')
    return Y.inspect(journal,path,ledger,ck,rk,trust,key,minimum,prior,e['successor'],e['required'])

def advance(old,old_sig,old_pin,e,sig,pin,root,ledger,minimum):
    auth(old,old_sig,root,old_pin,ledger,minimum);auth(e,sig,root,pin,ledger,minimum)
    if e['generation']!=old['generation']+1 or e['previous']!=old_pin:raise ValueError('ancestry')
    if any(e[k]!=old[k] for k in ('predecessor','successor')) or (old['required'] and not e['required']):raise ValueError('retention downgrade or transition change')
    return dict(authority='HOLD',required=e['required'])
