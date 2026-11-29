import importlib.util,tempfile,json,sqlite3,copy
from pathlib import Path
from cryptography.exceptions import InvalidSignature
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey
s=importlib.util.spec_from_file_location('admission',Path(__file__).with_name('g162-admission.py')); R=importlib.util.module_from_spec(s);s.loader.exec_module(R)
Q=R.C.load('g165-continuity');I=Q.I;V=I.V;C=R.C;H=C.H;P=C.P;A=R.A;rows=[]
def check(name,ok,kind='guard'):
 assert ok,name
 rows.append(dict(name=name,kind=kind))
def reject(fn):
 try:fn()
 except (ValueError,InvalidSignature):return True
 return False
with tempfile.TemporaryDirectory() as d:
 p=Path(d);j,k,f=[p/x for x in ('journal','store','forks')]
 for x in (j,k,f):x.mkdir()
 ledger='1'*64;key=Ed25519PrivateKey.generate();pub=key.public_key().public_bytes_raw()
 def sign(m,x):
  sig=key.sign(m.message(x));return x,sig,pub,m.fingerprint(x,sig),0
 t=sign(H,H.observe(j,k,ledger,0,H.ZERO));a=sign(P,dict(ledger=ledger,generation=0,previous=P.ZERO,journal_bytes=651,journal_entries=2,store_bytes=651,store_entries=2))
 z=sign(C,dict(ledger=ledger,generation=0,previous=H.ZERO,checkpoint=t[3],policy=a[3],forks=C.root(C.inventory(f,pub,ledger))))
 def keys():return {x.public_key().public_bytes_raw():x for x in [Ed25519PrivateKey.generate() for _ in range(3)]}
 w=keys();other=keys();r=sign(A,dict(ledger=ledger,generation=0,previous=A.ZERO,witnesses=sorted(x.hex() for x in w)))
 alt=sign(A,dict(r[0],witnesses=sorted(x.hex() for x in other)))
 path=p/'test.db';R.init(path);o=R.issue(path,ledger,0,z[3],r)
 def signatures(o,w):return {b:x.sign(R.message(o)) for b,x in w.items()}
 sigs=signatures(o,w)
 def run(rr=r,ss=sigs,oo=o):return R.consume(path,oo,rr,ss,j,k,f,ledger,*z,t,a)
 args=(o,ledger,pub,z[3],pub,r[3])
 def snap():return I.snapshot(path,ledger,pub,pub)
 def verify(pin):return I.verify(path,ledger,pub,pub,pin)
 def update(sql,args=()):
  with sqlite3.connect(path) as db:db.execute(sql,args)
 m0=snap();backup=path.read_bytes()
 def claim(m,n,prev):return sign(Q,dict(ledger=ledger,generation=n,previous=prev,inventory=I.fingerprint(m)))
 c0=claim(m0,0,A.ZERO)
 def step(old,manifest,new,minimum=0):return Q.advance(path,ledger,pub,pub,pub,minimum,old[0],old[1],old[3],manifest,new[0],new[1],new[3])
 B=C.load('g166-anchor');anchor=p/'anchor.db';B.init(anchor,c0[0],c0[1],m0,pub,ledger,c0[3]);old=anchor.read_bytes()
 run();m1=snap();c1=claim(m1,1,c0[3])
 def publish(c):return B.publish(anchor,path,ledger,pub,pub,pub,c0[3],0,c[0],c[1],c[3])
 def recover(minimum=0,genesis=c0[3]):return B.recover(anchor,pub,ledger,genesis,minimum)
 publish(c1);full=anchor.read_bytes();check('complete chain verified',recover(1)['pin']==c1[3]);check('duplicate rejected',reject(lambda:publish(c1)))
 with sqlite3.connect(anchor) as db:db.execute('DELETE FROM anchors WHERE generation=1')
 check('truncation rejected at current minimum',reject(lambda:recover(1)))
 check('truncation accepted at stale minimum',recover()['pin']==c0[3],'gap')
 anchor.write_bytes(full)
 with sqlite3.connect(anchor) as db:db.execute('UPDATE anchors SET record=? WHERE generation=0',(b'{}',))
 try:recover();ok=False
 except (ValueError,KeyError,InvalidSignature):ok=True
 check('corrupt historical record rejected',ok)
 anchor.write_bytes(full);path.write_bytes(backup)
 check('live receipt rollback detected by inventory',reject(lambda:verify(I.fingerprint(m1))))
 check('historical recovery ignores live rollback',recover(1)['pin']==c1[3],'gap')
 anchor.write_bytes(old);calt=claim(m0,1,c0[3]);publish(calt)
 check('alternate signed successor at same minimum accepted',recover(1)['pin']==calt[3] and calt[3]!=c1[3],'gap')
 replacement=claim(dict(ledger=ledger,rows=[]),0,A.ZERO);otheranchor=p/'replacement.db';B.init(otheranchor,replacement[0],replacement[1],dict(ledger=ledger,rows=[]),pub,ledger,replacement[3]);anchor.write_bytes(otheranchor.read_bytes())
 check('replacement genesis rejected against original pin',reject(recover))
 check('replacement genesis accepted with replaced pin',recover(0,replacement[3])['pin']==replacement[3],'gap')
 anchor.write_bytes(full);check('original chain restored',recover(1)['pin']==c1[3])
 check('external evidence roots unchanged',all(not list(x.iterdir()) for x in (j,k,f)))
print(json.dumps(dict(generation=167,results=rows,authority='HOLD'),indent=2))
