"""G134 simultaneous cooperative writer qualification. .dlw"""
import multiprocessing as mp, tempfile, json, importlib.util
from pathlib import Path
s=importlib.util.spec_from_file_location('publish',Path(__file__).with_name('g132-publish.py')); U=importlib.util.module_from_spec(s);s.loader.exec_module(U)
def candidate(raw):
    h=U.R.digest(raw); delta=[{}, {h:raw}, {}]; ledger='1'*64; before=[{}, {}, {}]
    inv=U.R.P.G.I.fingerprint(dict(ledger=ledger,objects=[[h,len(raw)]])); pin=U.R.fingerprint(U.R.claim(before,delta,ledger,inv)); return before,delta,ledger,inv,pin

def worker(i,raw,lr,identity,paths,j,barrier,q):
    try:
        args=candidate(raw);barrier.wait(10)
        result=U.publish(lr,identity,paths,j,*args);q.put((i,'PUBLISHED',result))
    except FileExistsError:q.put((i,'OCCUPIED',None))
    except Exception as e:q.put((i,'ERROR',repr(e)))

def trial(raws):
    ctx=mp.get_context('spawn')
    with tempfile.TemporaryDirectory() as d:
        p=Path(d);paths=[p/str(i) for i in range(3)];lr=p/'lock';j=p/'journal'
        for x in paths+[lr,j]:x.mkdir()
        st=lr.stat();identity=(st.st_dev,st.st_ino);barrier=ctx.Barrier(len(raws)+1);q=ctx.Queue()
        ps=[ctx.Process(target=worker,args=(i,raw,lr,identity,paths,j,barrier,q)) for i,raw in enumerate(raws)]
        try:
            for proc in ps:proc.start()
            barrier.wait(10); results=[q.get(timeout=15) for _ in ps]
            for proc in ps:proc.join(10)
            assert all(proc.exitcode==0 for proc in ps)
            wins=[x for x in results if x[1]=='PUBLISHED'];assert len(wins)==1 and sum(x[1]=='OCCUPIED' for x in results)==len(raws)-1,results
            i,_,r=wins[0];before,delta,ledger,inv,pin=candidate(raws[i]); recovered=U.recover(j,r['slot'],r['marker_pin'],before,ledger,inv,pin)
            assert recovered['delta']==delta and recovered['authority']=='HOLD'
            assert len(list(j.glob('*.commit')))==len(list(j.glob('*.payload')))==1
            assert all(not list(x.iterdir()) for x in paths)
            with U.R.P.L.transaction(lr,identity,0):pass
            return dict(writers=len(raws),winner=i,published=1,occupied=len(raws)-1,markers=1,payloads=1,live_unchanged=True,lock_reacquired=True,authority='HOLD')
        finally:
            for proc in ps:
                if proc.is_alive():proc.kill();proc.join()
            q.close();q.join_thread()
if __name__=='__main__':
    results=[]
    for n in (2,4,8):
        for mode in ('identical','divergent'):
            raws=[b'same' if mode=='identical' else f'candidate-{i}'.encode() for i in range(n)]
            results.append(dict(mode=mode,**trial(raws)))
    print(json.dumps(dict(generation=134,scenarios=results,authority='HOLD'),indent=2))
