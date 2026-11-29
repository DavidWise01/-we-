"""G143 custody adversarial qualification; disposable fixtures. .dlw"""
import importlib.util,tempfile,json
from pathlib import Path
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey
s=importlib.util.spec_from_file_location('recovery',Path(__file__).with_name('g142-recovery.py')); R=importlib.util.module_from_spec(s);s.loader.exec_module(R);G=R.G;T=G.load('g134-test')
def run():
 results=[]
 def check(name,kind,ok):
  assert ok,name
  results.append(dict(name=name,kind=kind))
 def reject(f):
  try:f()
  except (ValueError,FileNotFoundError):return True
  return False
 with tempfile.TemporaryDirectory() as d:
  p=Path(d);paths=[p/str(i) for i in range(3)];o,l,j,k=[p/x for x in ('outer','lock','journal','store')]
  for x in paths+[o,l,j,k]:x.mkdir()
  def ident(x):s=x.stat();return s.st_dev,s.st_ino
  a,b,c,e=[T.candidate(x) for x in (b'first',b'second',b'third',b'fourth')];ledger=a[2];key=Ed25519PrivateKey.generate();pub=key.public_key().public_bytes_raw()
  def pins():
   prior=G.C.I.snapshot(j,ledger);claim=G.D.snapshot(j,k,ledger);sig=key.sign(G.D.message(claim));return prior,G.C.I.fingerprint(prior),claim,sig,pub,G.D.fingerprint(claim,sig)
  def call(x,t):return G.admit(o,ident(o),l,ident(l),paths,j,k,*x,*t)
  w=call(a,pins())['result'];r=call(b,pins())['result'];t=pins()
  def observe(t):return R.inspect(j,k,ledger,*t)
  f=k/(r['index']+'.index');raw=f.read_bytes();f.unlink()
  check('committed index omission blocks admission','guard',reject(lambda:call(c,t)))
  check('committed index omission blocks recovery','guard',reject(lambda:observe(t)));f.write_bytes(raw)
  with G.U.R.P.L.transaction(o,ident(o),0):
   rival=G.D.R.retain(l,ident(l),paths,j,k,*c,w['marker_pin'])
  check('direct retention bypasses outer lock','gap',rival['state']=='COMPETING_RETAINED')
  check('old exact discovery blocks next admission','guard',reject(lambda:call(e,t)))
  check('recovery identifies additions','guard',observe(t)['state']=='UNCOMMITTED_ADDITIONS')
  newer=pins();idx=k/(rival['index']+'.index');payload=k/(rival['payload']+'.payload');ir=idx.read_bytes();pr=payload.read_bytes();idx.unlink()
  check('orphan payload classified','guard',observe(t)['state']=='PAYLOAD_ONLY')
  orphan=pins();check('signed orphan inventory permits admission','gap',call(a,orphan)['result']['state']=='IDENTICAL_WINNER')
  payload.unlink();check('newer commitment detects omission','guard',reject(lambda:observe(newer)))
  check('stale commitment misses removed competitor','gap',observe(t)['state']=='PREDECESSOR_ONLY')
  payload.write_bytes(pr);idx.write_bytes(ir)
  check('restored evidence accepted','guard',observe(newer)['state']=='PREDECESSOR_ONLY')
  check('winner bytes recovered','guard',G.U.recover(j,w['slot'],w['marker_pin'],a[0],*a[2:])['delta']==a[1])
  check('live surfaces unchanged and authority held','guard',all(not list(x.iterdir()) for x in paths) and observe(newer)['authority']=='HOLD')
 return dict(generation=143,results=results,authority='HOLD')
if __name__=='__main__':print(json.dumps(run(),indent=2))
