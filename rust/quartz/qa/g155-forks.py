"""G155 append-only signed policy fork observations. .dlw"""
import importlib.util, hashlib, json, os, fcntl, stat, re, tempfile
from pathlib import Path
s=importlib.util.spec_from_file_location('policy',Path(__file__).with_name('g153-policy.py')); P=importlib.util.module_from_spec(s);s.loader.exec_module(P)
MAX_FILES=8192; MAX_RECORD=4096

def encode(x):return json.dumps(x,sort_keys=True,separators=(',',':')).encode('ascii')
def record(prior,current,key,ledger):
    P.advance(*prior,*current,key,ledger,0)
    return dict(prior=prior[0],prior_sig=prior[1].hex(),policy=current[0],signature=current[1].hex(),key=key.hex())
def scan(fd,key,ledger):
    rows=[]
    for name in os.listdir(fd):
        if len(rows)>=MAX_FILES or not re.fullmatch('[0-9a-f]{64}\.json',name):raise ValueError('inventory')
        f=os.open(name,os.O_RDONLY|os.O_NOFOLLOW|os.O_NONBLOCK,dir_fd=fd)
        with os.fdopen(f,'rb') as stream:
            st=os.fstat(stream.fileno())
            if not stat.S_ISREG(st.st_mode) or st.st_size>MAX_RECORD:raise ValueError('record size/type')
            raw=stream.read(MAX_RECORD+1)
        if len(raw)>MAX_RECORD or hashlib.sha256(raw).hexdigest()+'.json'!=name:raise ValueError('record digest')
        x=json.loads(raw)
        if set(x)!={'prior','prior_sig','policy','signature','key'} or x['key']!=key.hex() or encode(x)!=raw:raise ValueError('record schema')
        a=x['prior'];b=x['policy'];sa=bytes.fromhex(x['prior_sig']);sb=bytes.fromhex(x['signature'])
        if record((a,sa,P.fingerprint(a,sa)),(b,sb,P.fingerprint(b,sb)),key,ledger)!=x:raise ValueError('record verification')
        rows.append((name,b['generation'],b['previous'],P.fingerprint(b,sb)))
    return sorted(rows)
def observe(root,prior,current,key,ledger):
    raw=encode(record(prior,current,key,ledger));name=hashlib.sha256(raw).hexdigest()+'.json'
    if len(raw)>MAX_RECORD:raise ValueError('record bound')
    fd=os.open(root,os.O_RDONLY|os.O_DIRECTORY|os.O_NOFOLLOW)
    try:
        fcntl.flock(fd,fcntl.LOCK_EX);rows=scan(fd,key,ledger)
        added=name not in {r[0] for r in rows}
        if added:
            if len(rows)>=MAX_FILES:raise ValueError('capacity')
            # Exclusive final filename; interruption during write fails closed on scan.
            out=os.open(name,os.O_WRONLY|os.O_CREAT|os.O_EXCL|os.O_NOFOLLOW,0o600,dir_fd=fd)
            with os.fdopen(out,'wb') as stream:stream.write(raw);stream.flush();os.fsync(stream.fileno())
            os.fsync(fd)
        rows=scan(fd,key,ledger);b=current[0]
        branches=sorted({r[3] for r in rows if r[1:3]==(b['generation'],b['previous'])})
        return dict(state='FORK' if len(branches)>1 else 'SINGLE',branches=branches,added=added,authority='HOLD')
    finally:os.close(fd)
