"""G124 nonce highwater: pinned history, no automatic authority. .dlw"""
import os, re, stat, hashlib, json, fcntl
MAX_RECORDS=8192
LIMIT=4096

def canonical(x): return json.dumps(x,sort_keys=True,separators=(',',':')).encode()
def fingerprint(m): return hashlib.sha256(b'G124\0'+canonical(m)).hexdigest()
def snapshot(root,ledger):
    if not isinstance(ledger,str) or not re.fullmatch('[0-9a-f]{64}',ledger) or ledger=='0'*64: raise ValueError('ledger')
    fd=os.open(root,os.O_RDONLY|os.O_DIRECTORY|os.O_NOFOLLOW)
    try:
        fcntl.flock(fd,fcntl.LOCK_SH)
        rows={}
        with os.scandir(fd) as entries:
            for e in entries:
                if len(rows)>=MAX_RECORDS: raise ValueError('count')
                if not re.fullmatch('[0-9a-f]{64}\.(issued|used)',e.name): raise ValueError('name')
                with os.fdopen(os.open(e.name,os.O_RDONLY|os.O_NOFOLLOW|os.O_NONBLOCK,dir_fd=fd),'rb') as f:
                    st=os.fstat(f.fileno())
                    if not stat.S_ISREG(st.st_mode) or not 0<st.st_size<=LIMIT: raise ValueError('size/type')
                    b=f.read(LIMIT+1)
                if len(b)!=st.st_size: raise ValueError('size changed')
                if e.name.endswith('.used'):
                    if b!=b'consumed\n': raise ValueError('marker')
                else:
                    d=json.loads(b)
                    if type(d) is not dict or set(d)!={'ledger','roster','prior'} or d['ledger']!=ledger or type(d['prior']) is not dict or d['prior'].get('ledger')!=ledger: raise ValueError('issued schema')
                rows[e.name]=hashlib.sha256(b).hexdigest()
        if any(n.endswith('.used') and n[:-5]+'.issued' not in rows for n in rows): raise ValueError('orphan marker')
        return dict(ledger=ledger,records=sorted([n,h] for n,h in rows.items()))
    finally: os.close(fd)

def advance(root,prior,pin):
    if fingerprint(prior)!=pin: raise ValueError('pin')
    if type(prior) is not dict or set(prior)!={'ledger','records'} or type(prior['records']) is not list or len(prior['records'])>MAX_RECORDS: raise ValueError('prior')
    old={}
    for row in prior['records']:
        if type(row) is not list or len(row)!=2 or not isinstance(row[0],str) or not re.fullmatch('[0-9a-f]{64}\.(issued|used)',row[0]) or not isinstance(row[1],str) or not re.fullmatch('[0-9a-f]{64}',row[1]) or row[0] in old: raise ValueError('prior row')
        old[row[0]]=row[1]
    if prior['records']!=sorted([n,h] for n,h in old.items()): raise ValueError('order')
    current=snapshot(root,prior['ledger']); new=dict(current['records'])
    if any(new.get(n)!=h for n,h in old.items()): raise ValueError('historical nonce omission or mutation')
    return dict(manifest=current,pin=fingerprint(current),added=sorted(set(new)-set(old)),authority='HOLD')
