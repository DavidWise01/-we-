"""G132 marker-aware publication in separate journal; no live adoption. .dlw"""
import os, json, tempfile, base64, re, importlib.util
from pathlib import Path
s=importlib.util.spec_from_file_location('reconcile',Path(__file__).with_name('g131-reconcile.py')); R=importlib.util.module_from_spec(s);s.loader.exec_module(R)
MAX_PAYLOAD=192*1024**2

def put(root,name,raw):
    fd,tmp=tempfile.mkstemp(prefix='.g132-',dir=root)
    try:
        with os.fdopen(fd,'wb') as f:f.write(raw);f.flush();os.fsync(f.fileno())
        os.link(tmp,Path(root)/name)
        d=os.open(root,os.O_RDONLY|os.O_DIRECTORY)
        try:os.fsync(d)
        finally:os.close(d)
    finally:os.unlink(tmp)

def read(root,name,limit):
    import stat
    with os.fdopen(os.open(Path(root)/name,os.O_RDONLY|os.O_NOFOLLOW|os.O_NONBLOCK),'rb') as f:
        st=os.fstat(f.fileno())
        if not stat.S_ISREG(st.st_mode) or st.st_size>limit:raise ValueError('file bound/type')
        b=f.read(limit+1)
        if len(b)!=st.st_size:raise ValueError('size changed')
        return b

def publish(lockroot,identity,paths,journal,before,delta,ledger,inventory,pin):
    if len(paths)!=3 or len({Path(p).resolve() for p in [*paths,lockroot,journal]})!=5:raise ValueError('distinct roots')
    with R.P.L.transaction(lockroot,identity):
        c=R.claim(before,delta,ledger,inventory)
        if R.fingerprint(c)!=pin:raise ValueError('candidate pin')
        budget=[R.P.MAX_BYTES,R.P.MAX_FILES]
        if [R.P.capture(p,budget) for p in paths]!=before:raise ValueError('stale base')
        slot=R.digest(b'G132-base\0'+R.canonical([ledger,c['base']]))
        payload=R.canonical([c,[{k:base64.b64encode(v).decode('ascii') for k,v in x.items()} for x in delta]])
        if len(payload)>MAX_PAYLOAD:raise ValueError('payload bound')
        h=R.digest(payload); name=h+'.payload'; marker=slot+'.commit'
        if (Path(journal)/marker).exists():raise FileExistsError('occupied base')
        try:put(journal,name,payload)
        except FileExistsError:
            if read(journal,name,MAX_PAYLOAD)!=payload:raise ValueError('payload mismatch')
        body=R.canonical(dict(slot=slot,candidate=pin,payload=h))
        put(journal,marker,body)
        return dict(slot=slot,marker_pin=R.digest(body),state='PUBLISHED_UNSIGNED',authority='HOLD')

def recover(journal,slot,marker_pin,before,ledger,inventory,pin):
    if not isinstance(slot,str) or not re.fullmatch('[0-9a-f]{64}',slot):raise ValueError('slot')
    b=read(journal,slot+'.commit',4096)
    if R.digest(b)!=marker_pin:raise ValueError('marker pin')
    m=json.loads(b)
    if set(m)!={'slot','candidate','payload'} or m['slot']!=slot or m['candidate']!=pin or not re.fullmatch('[0-9a-f]{64}',m['payload']):raise ValueError('marker')
    p=read(journal,m['payload']+'.payload',MAX_PAYLOAD)
    if R.digest(p)!=m['payload']:raise ValueError('payload digest')
    c,encoded=json.loads(p); delta=[{k:base64.b64decode(v,validate=True) for k,v in x.items()} for x in encoded]
    expected=R.claim(before,delta,ledger,inventory)
    if c!=expected or R.fingerprint(c)!=pin or slot!=R.digest(b'G132-base\0'+R.canonical([ledger,c['base']])):raise ValueError('candidate binding')
    return dict(delta=delta,state='PUBLISHED_UNSIGNED',authority='HOLD')
