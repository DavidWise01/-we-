"""G138 append-only journal continuity, observation only. .dlw"""
import re,importlib.util
from pathlib import Path
s=importlib.util.spec_from_file_location('inventory',Path(__file__).with_name('g137-inventory.py')); I=importlib.util.module_from_spec(s);s.loader.exec_module(I)
def hex64(x):return isinstance(x,str) and re.fullmatch('[0-9a-f]{64}',x) is not None
def validate(m):
    if type(m) is not dict or set(m)!={'ledger','files'} or not hex64(m['ledger']) or m['ledger']=='0'*64 or type(m['files']) is not list or len(m['files'])>I.MAX_FILES:raise ValueError('manifest')
    rows={};total=0
    for row in m['files']:
        if type(row) is not list or len(row)!=3:raise ValueError('row')
        name,n,h=row
        if not isinstance(name,str) or not re.fullmatch(r'[0-9a-f]{64}\.(commit|payload)|\.g132-[a-zA-Z0-9_-]+',name) or name in rows or not hex64(h):raise ValueError('name/hash')
        if type(n) is not int or not 0<n<=(4096 if name.endswith('.commit') else I.MAX_PAYLOAD):raise ValueError('length')
        if name.endswith('.payload') and name!=h+'.payload':raise ValueError('address')
        rows[name]=[n,h];total+=n
    if total>I.MAX_BYTES or m['files']!=sorted([k,*v] for k,v in rows.items()):raise ValueError('bound/order')
    return rows
def advance(root,prior,pin):
    old=validate(prior)
    if I.fingerprint(prior)!=pin:raise ValueError('predecessor pin')
    current=I.snapshot(root,prior['ledger']);new=validate(current)
    if any(new.get(k)!=v for k,v in old.items()):raise ValueError('historical omission or mutation')
    claim=dict(ledger=prior['ledger'],previous=pin,current=I.fingerprint(current),added=sorted([k,*v] for k,v in new.items() if k not in old))
    return dict(claim=claim,manifest=current,transition=I.digest(b'G138\0'+I.canonical(claim)),authority='HOLD')
