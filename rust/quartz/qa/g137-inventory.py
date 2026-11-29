"""G137 pinned journal inventory; observation only. .dlw"""
import os,stat,re,json,hashlib,fcntl
MAX_FILES=8192
MAX_BYTES=512*1024**2
MAX_PAYLOAD=192*1024**2

def canonical(x):return json.dumps(x,sort_keys=True,separators=(',',':')).encode()
def digest(x):return hashlib.sha256(x).hexdigest()
def fingerprint(m):return digest(b'G137\0'+canonical(m))
def snapshot(root,ledger):
    if not isinstance(ledger,str) or not re.fullmatch('[0-9a-f]{64}',ledger) or ledger=='0'*64:raise ValueError('ledger')
    fd=os.open(root,os.O_RDONLY|os.O_DIRECTORY|os.O_NOFOLLOW)
    try:
        fcntl.flock(fd,fcntl.LOCK_SH)
        rows={}; markers={}; total=0
        with os.scandir(fd) as es:
            for e in es:
                if len(rows)>=MAX_FILES:raise ValueError('entry bound')
                if not re.fullmatch(r'[0-9a-f]{64}\.(commit|payload)|\.g132-[a-zA-Z0-9_-]+',e.name):raise ValueError('name')
                limit=4096 if e.name.endswith('.commit') else MAX_PAYLOAD
                with os.fdopen(os.open(e.name,os.O_RDONLY|os.O_NOFOLLOW|os.O_NONBLOCK,dir_fd=fd),'rb') as f:
                    st=os.fstat(f.fileno());total+=st.st_size
                    if not stat.S_ISREG(st.st_mode) or not 0<st.st_size<=limit or total>MAX_BYTES:raise ValueError('bound/type')
                    h=hashlib.sha256();n=0;parts=[]
                    while b:=f.read(1024**2):
                        n+=len(b)
                        if n>st.st_size:raise ValueError('size changed')
                        h.update(b)
                        if e.name.endswith('.commit'):parts.append(b)
                    if n!=st.st_size:raise ValueError('size changed')
                sha=h.hexdigest();rows[e.name]=[n,sha]
                if e.name.endswith('.payload') and e.name!=sha+'.payload':raise ValueError('payload address')
                if e.name.endswith('.commit'):
                    raw=b''.join(parts);m=json.loads(raw)
                    if type(m) is not dict or set(m)!={'slot','candidate','payload'} or canonical(m)!=raw or not all(isinstance(v,str) and re.fullmatch('[0-9a-f]{64}',v) for v in m.values()) or e.name!=m['slot']+'.commit':raise ValueError('marker schema')
                    markers[e.name]=m['payload']+'.payload'
        if any(v not in rows for v in markers.values()):raise ValueError('missing payload')
        return dict(ledger=ledger,files=sorted([k,*v] for k,v in rows.items()))
    finally:os.close(fd)
def verify(root,ledger,pin):
    m=snapshot(root,ledger)
    if fingerprint(m)!=pin:raise ValueError('inventory pin')
    return dict(manifest=m,authority='HOLD')
