import importlib.util,tempfile,json,os,signal,sqlite3
from cryptography.exceptions import InvalidSignature
from pathlib import Path
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey
s=importlib.util.spec_from_file_location('receipt',Path(__file__).with_name('g158-receipt.py')); R=importlib.util.module_from_spec(s);s.loader.exec_module(R)
C=R.C;H=C.H;P=C.P;rows=[]
with tempfile.TemporaryDirectory() as d:
 p=Path(d);j,k,f=[p/x for x in ('journal','store','forks')]
 for x in (j,k,f):x.mkdir()
 ledger='1'*64;key=Ed25519PrivateKey.generate();pub=key.public_key().public_bytes_raw()
 def sign(m,x):
  sig=key.sign(m.message(x));return x,sig,pub,m.fingerprint(x,sig),0
 t=sign(H,H.observe(j,k,ledger,0,H.ZERO));a=sign(P,dict(ledger=ledger,generation=0,previous=P.ZERO,journal_bytes=651,journal_entries=2,store_bytes=651,store_entries=2))
 z=sign(C,dict(ledger=ledger,generation=0,previous=H.ZERO,checkpoint=t[3],policy=a[3],forks=C.root(C.inventory(f,pub,ledger))))
 keys=[Ed25519PrivateKey.generate() for _ in range(3)];roster=tuple(x.public_key().public_bytes_raw() for x in keys)
 def check(name,ok,kind='guard'):
  assert ok,name
  rows.append(dict(name=name,kind=kind))
 def reject(fn):
  try:fn()
  except (ValueError,InvalidSignature):return True
  return False
 path=p/'test.db';R.init(path);obs=R.issue(path,ledger,0,z[3]);sigs={b:x.sign(R.W.message(obs)) for b,x in zip(roster,keys)}
 def run(rr=roster,ss=sigs,zz=z,aa=a):return R.consume(path,obs,rr,ss,j,k,f,ledger,*zz,t,aa)
 check('missing witness rejected',reject(lambda:run(roster[:2],sigs)))
 check('invalid request leaves issued',R.inspect(path,obs['challenge'])['state']=='ISSUED')
 backup=path.read_bytes();receipt=run();check('valid receipt retained',R.inspect(path,obs['challenge'])['receipt']==receipt)
 check('committed replay rejected',reject(run))
 with sqlite3.connect(path) as db:
  forged=dict(receipt,authority='PROMOTED');db.execute('UPDATE challenges SET receipt=?',(C.F.encode(forged),))
 check('inspection returns forged authority',R.inspect(path,obs['challenge'])['receipt']['authority']=='PROMOTED','gap')
 path.write_bytes(backup);check('rollback restores issued challenge',R.inspect(path,obs['challenge'])['state']=='ISSUED','gap')
 check('rollback permits replay',run()==receipt,'gap')
 path.write_bytes(backup)
 other=[Ed25519PrivateKey.generate() for _ in range(3)];rr=tuple(x.public_key().public_bytes_raw() for x in other);ss={b:x.sign(R.W.message(obs)) for b,x in zip(rr,other)}
 check('replacement caller roster accepted',run(rr,ss)['authority']=='HOLD','gap')
 path.write_bytes(backup)
 aa=sign(P,dict(a[0],store_bytes=2000));check('component policy substitution rejected',reject(lambda:run(aa=aa)))
 check('failed substitution leaves issued',R.inspect(path,obs['challenge'])['state']=='ISSUED')
 check('original receipt reproducible',run()==receipt)
 check('live evidence roots unchanged',all(not list(x.iterdir()) for x in (j,k,f)))
print(json.dumps(dict(generation=159,results=rows,authority='HOLD'),indent=2))
