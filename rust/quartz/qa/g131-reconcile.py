"""G131 pinned prepared delta reconciliation; observation only. .dlw"""
import hashlib,json,re,importlib.util
from pathlib import Path
s=importlib.util.spec_from_file_location('prepare',Path(__file__).with_name('g130-prepare.py')); P=importlib.util.module_from_spec(s);s.loader.exec_module(P)
def digest(x):return hashlib.sha256(x).hexdigest()
def canonical(x):return json.dumps(x,sort_keys=True,separators=(',',':')).encode()
def describe(rows):
    if type(rows) is not list or len(rows)!=3:raise ValueError('surfaces')
    count=total=0; out=[]
    for surface in rows:
        if type(surface) is not dict:raise ValueError('surface')
        entries=[]
        for name,raw in surface.items():
            if not isinstance(name,str) or not re.fullmatch('[a-zA-Z0-9._-]{1,255}',name) or name in ('.','..') or type(raw) is not bytes:raise ValueError('entry')
            count+=1;total+=len(raw)
            if count>P.MAX_FILES or total>P.MAX_BYTES:raise ValueError('bound')
            entries.append([name,len(raw),digest(raw)])
        out.append(sorted(entries))
    return out
def claim(before,additions,ledger,inventory_pin):
    if not isinstance(ledger,str) or not re.fullmatch('[0-9a-f]{64}',ledger) or ledger=='0'*64:raise ValueError('ledger')
    base=describe(before); delta=describe(additions); after=[]
    for old,new in zip(before,additions):
        if old.keys() & new.keys():raise ValueError('overwrite')
        after.append(dict(old,**new))
    describe(after)
    objects=[]
    for name,raw in after[1].items():
        if name.startswith('.g105-'):continue
        if name!=digest(raw) or not 0<len(raw)<=P.G.I.LIMIT:raise ValueError('object address')
        objects.append([name,len(raw)])
    manifest=dict(ledger=ledger,objects=sorted(objects))
    P.G.T.validate(manifest)
    if P.G.I.fingerprint(manifest)!=inventory_pin:raise ValueError('prospective inventory')
    return dict(ledger=ledger,base=base,delta=delta,inventory=inventory_pin)
def fingerprint(c):return digest(b'G131\0'+canonical(c))
def verify(lockroot,identity,paths,before,additions,ledger,inventory_pin,pin):
    if len(paths)!=3 or len({Path(p).resolve() for p in [*paths,lockroot]})!=4:raise ValueError('distinct roots')
    with P.L.transaction(lockroot,identity):
        c=claim(before,additions,ledger,inventory_pin)
        if fingerprint(c)!=pin:raise ValueError('candidate pin')
        budget=[P.MAX_BYTES,P.MAX_FILES]
        if [P.capture(p,budget) for p in paths]!=before:raise ValueError('stale base')
        return dict(claim=c,state='RECONCILED_UNSIGNED',authority='HOLD')
