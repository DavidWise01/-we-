"""G130 isolated candidate preparation; no live publication. .dlw"""
import os, stat, tempfile, importlib.util
from pathlib import Path

def load(n):
    s=importlib.util.spec_from_file_location(n,Path(__file__).with_name(n+'.py'));m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
L=load('g129-lock'); G=load('g125-gate')
MAX_BYTES=128*1024**2
MAX_FILES=8192

def capture(root,budget):
    rows={}
    fd=os.open(root,os.O_RDONLY|os.O_DIRECTORY|os.O_NOFOLLOW)
    try:
        with os.scandir(fd) as es:
            for e in es:
                budget[1]-=1
                if budget[1]<0:raise ValueError('file budget')
                with os.fdopen(os.open(e.name,os.O_RDONLY|os.O_NOFOLLOW|os.O_NONBLOCK,dir_fd=fd),'rb') as f:
                    st=os.fstat(f.fileno())
                    if not stat.S_ISREG(st.st_mode) or st.st_size>budget[0]:raise ValueError('snapshot bound/type')
                    raw=f.read(st.st_size+1)
                    if len(raw)!=st.st_size:raise ValueError('size changed')
                budget[0]-=len(raw);rows[e.name]=raw
        return rows
    finally:os.close(fd)

def prepare(lockroot,identity,*args,nonces,**kwargs):
    paths=[Path(args[3]),Path(args[4]),Path(nonces)]
    if len({p.resolve() for p in paths+[Path(lockroot)]})!=4:raise ValueError('distinct roots')
    with L.transaction(lockroot,identity):
        budget=[MAX_BYTES,MAX_FILES]; before=[capture(p,budget) for p in paths]
        with tempfile.TemporaryDirectory() as tmp:
            stages=[Path(tmp)/str(i) for i in range(3)]
            for p,rows in zip(stages,before):
                p.mkdir()
                for name,raw in rows.items():(p/name).write_bytes(raw)
            a=list(args);a[3],a[4]=stages[:2]
            result=G.ingest(*a,nonces=stages[2],**kwargs)
            budget=[MAX_BYTES,MAX_FILES];after=[capture(p,budget) for p in stages]
            for old,new in zip(before,after):
                if any(new.get(k)!=v for k,v in old.items()):raise ValueError('staged historical mutation')
            budget=[MAX_BYTES,MAX_FILES]
            if [capture(p,budget) for p in paths]!=before:raise ValueError('live snapshot changed')
            return dict(result=result, additions=[{k:v for k,v in new.items() if k not in old} for old,new in zip(before,after)],authority='HOLD')
