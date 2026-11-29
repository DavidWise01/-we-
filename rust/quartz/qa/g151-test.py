"""G151 adversarial highwater qualification, disposable fixtures. .dlw"""
import importlib.util,tempfile,json
from pathlib import Path
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey
s=importlib.util.spec_from_file_location('recovery',Path(__file__).with_name('g150-recovery.py')); X=importlib.util.module_from_spec(s);s.loader.exec_module(X)
B=X.B;H=X.H;G=X.G;T=G.load('g134-test');Q=G.load('g147-reconcile');results=[]
def check(name,ok,kind='guard'):
 assert ok,name
 results.append(dict(name=name,kind=kind))
def reject(fn):
 try:fn()
 except (ValueError,FileNotFoundError):return True
 return False
with tempfile.TemporaryDirectory() as d:
 p=Path(d);paths=[p/str(i) for i in range(3)];l,j,k=[p/x for x in ('lock','journal','store')]
 for x in paths+[l,j,k]:x.mkdir()
 st=l.stat();identity=(st.st_dev,st.st_ino);a,b,c=[T.candidate(x) for x in (b'first',b'second',b'third')];ledger=a[2];key=Ed25519PrivateKey.generate();pub=key.public_key().public_bytes_raw()
 def sign(x):
  sig=key.sign(H.message(x));return x,sig,pub,H.fingerprint(x,sig),x['generation']
 def call(x,t,**kw):return B.admit(l,identity,paths,j,k,*x,*t,**kw)
 def capture(t):return (*t,G.C.I.snapshot(j,ledger),G.D.snapshot(j,k,ledger))
 def observe(t):return X.inspect(j,k,ledger,*t)
 def files():return {x.name:x.read_bytes() for x in k.iterdir()}
 t0=sign(H.observe(j,k,ledger,0,H.ZERO));w=call(a,t0);t1=sign(w['successor']);p1=capture(t1)
 check('small caller capacity rejects competitor',reject(lambda:call(b,t1,max_bytes=651)))
 check('capacity rejection leaves store empty',not files())
 r=call(b,t1,max_bytes=2000);t2=sign(r['successor']);p2=capture(t2);saved=files()
 check('unsigned capacity expansion accepted',r['result']['state']=='COMPETING_RETAINED','gap')
 check('old checkpoint rejects current evidence',reject(lambda:call(c,t1)))
 idx=k/(r['result']['index']+'.index');idx.unlink()
 check('committed index omission rejected',reject(lambda:observe(p2)))
 check('orphan classified under older checkpoint',observe(p1)['state']=='INCOMPLETE_EVIDENCE')
 orphan=sign(H.observe(j,k,ledger,2,t1[3]));check('signed orphan admission rejected',reject(lambda:call(a,orphan)))
 idx.write_bytes(saved[idx.name]);check('restored checkpoint accepted',observe(p2)['state']=='PREDECESSOR_ONLY')
 for x in k.iterdir():x.unlink()
 check('newer checkpoint detects deleted pair',reject(lambda:observe(p2)))
 check('retained higher minimum rejects old checkpoint',reject(lambda:call(c,(*t1[:4],2))))
 check('stale trust inputs accept rollback',observe(p1)['state']=='PREDECESSOR_ONLY','gap')
 alt=G.D.R.retain(l,identity,paths,j,k,*c,w['result']['marker_pin']);check('legacy retention bypasses signed preflight',alt['state']=='COMPETING_RETAINED','gap')
 talt=sign(H.observe(j,k,ledger,2,t1[3]));check('alternate successor accepted from stale predecessor',Q.verify(j,k,ledger,t1[0],t1[1],t1[3],p1[5],p1[6],talt[0],talt[1],talt[3],pub,1)['authority']=='HOLD','gap')
 check('original winner recovered',B.U.recover(j,w['result']['slot'],w['result']['marker_pin'],a[0],*a[2:])['delta']==a[1])
 check('live surfaces unchanged',all(not list(x.iterdir()) for x in paths))
print(json.dumps(dict(generation=151,results=results,authority='HOLD'),indent=2))
