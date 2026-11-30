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
 F=C.load('g171-forks');fp=p/'fork.db';F.init(fp)
 def pack(c,m):return c[0],c[1],c[3],m
 prior=pack(c0,m0);first=pack(c1,m1);alt=pack(claim(m0,1,c0[3]),m0)
 def see(x=first,pr=prior,key=pub):return F.observe(fp,pr,x,key,ledger)
 B.publish(anchor,path,ledger,pub,pub,pub,c0[3],0,c1[0],c1[1],c1[3])
 K=C.load('g172-constitution');identity=dict(ledger=ledger,genesis=c0[3],generation=1,head=c1[3],inventory=I.fingerprint(m1))
 def inv():return K.inventory(fp,pub,ledger)
 def constitutional(n,prev,rows,**kw):return sign(K,dict(dict(ledger=ledger,generation=n,previous=prev,identity=identity,forks=K.root(rows)),**kw))
 def verify(x):return K.verify(anchor,path,fp,pub,pub,pub,pub,x[0],x[1],x[3],0)
 def advance(a,ar,b):return K.advance(anchor,path,fp,pub,pub,pub,pub,a[0],a[1],a[3],ar,b[0],b[1],b[3],0)
 W=C.load('g173-witness');see();see(alt);v=constitutional(0,A.ZERO,inv())
 import secrets
 observation=dict(ledger=ledger,generation=0,constitution=v[3],roster=r[3],challenge=secrets.token_hex(32))
 def signed(o,ks=w):return {b:x.sign(W.message(o)) for b,x in ks.items()}
 signatures173=signed(observation)
 def attempt(o=observation,expected=observation,ss=signatures173,roster=r,claim=v,minimum=0):
  return W.verify(anchor,path,fp,pub,pub,pub,pub,claim[0],claim[1],claim[3],minimum,roster,o,expected,ss)
 import os,signal
 G=C.load('g174-receipt');before=[x.read_bytes() for x in (anchor,path,fp)]
 db=p/'observations.db';G.init(db);ob=G.issue(db,ledger,0,v[3],r[3]);ss=signed(ob);issued=db.read_bytes()
 def consume():return G.consume(db,anchor,path,fp,pub,pub,pub,pub,v[0],v[1],v[3],0,r,ob,ss)
 consume();full=db.read_bytes();J=C.load('g177-verify');rr=inv();raw=G.encode(G.inspect(db,ob['challenge'])['receipt'])
 N=C.load('g178-inventory');trust={(v[3],r[3]):(rr,0,0)}
 def inventory():return N.snapshot(db,ledger,pub,pub,trust)
 m=inventory();pin=N.fingerprint(m)
 def pinned():return N.verify(db,ledger,pub,pub,trust,pin)
 T=C.load('g179-continuity')
 def tc(m,n,prev):return sign(T,dict(ledger=ledger,generation=n,previous=prev,inventory=N.fingerprint(m)))
 U=C.load('g180-trust');root=Ed25519PrivateKey.generate();rootpub=root.public_key().public_bytes_raw()
 hw=tc(m,0,A.ZERO)
 def component(x):return dict(key=pub.hex(),pin=x[3],generation=x[0]['generation'])
 envelope=dict(ledger=ledger,generation=0,previous=A.ZERO,constitution=component(v),roster=component(r),highwater=component(hw))
 def seal(x):
  sig=root.sign(U.message(x));return x,sig,U.fingerprint(x,sig)
 e=seal(envelope)
 def verify180(e=e,pin=e[2],minimum=0,cc=v,ro=r,hh=hw,key=rootpub):return U.verify(db,e[0],e[1],key,pin,ledger,minimum,cc[:2],ro[:2],hh[:2],rr)
 L=C.load('g181-admission')
 ob2=G.issue(db,ledger,0,v[3],r[3]);ss2=signed(ob2);m2=inventory();hw2=tc(m2,1,hw[3]);e2=seal(dict(envelope,highwater=component(hw2)))
 baseline=db.read_bytes()
 def admit(env=e2,pin=e2[2],rootkey=rootpub,cc=v,ro=r,hh=hw2,obs=ob2,sigs=ss2):
  return L.consume(db,anchor,path,fp,pub,pub,rootkey,pin,0,env[:2],cc[:2],ro[:2],hh[:2],rr,obs,sigs)
 X=C.load('g182-recovery');results=[]
 prior=(hw2[0],hw2[1],hw2[3],m2)
 # Derive the signed expected successor once from an actual admission, then restore fixture.
 admit();m3=inventory();h3=tc(m3,2,hw2[3]);db.write_bytes(baseline)
 current=h3[:2]+(h3[3],)
 journal=p/'successor.db';X.init(journal);empty=journal.read_bytes()
 def publish(cur=current):return X.publish(journal,db,ledger,pub,pub,trust,pub,0,prior,cur)
 def inspect(pin=h3[3]):return X.inspect(journal,db,ledger,pub,pub,trust,pub,0,prior,pin)
 Z=C.load('g188-recovery');store=p/'heads.db';Z.I.init(store)
 def pack(h,m):return h[0],h[1],h[3],m
 def exp(e):
  s=root.sign(Z.E.message(e));return e,s,Z.E.fingerprint(e,s)
 pe=exp(dict(ledger=ledger,generation=0,previous=A.ZERO,predecessor=prior[2],successor=h3[3],required=False))
 re=exp(dict(pe[0],generation=1,previous=pe[2],required=True))
 def snap():return Z.I.snapshot(store,pub,ledger)
 def seal188(n,prev,e,m):
  c=dict(ledger=ledger,generation=n,previous=prev,expectation=e[2],inventory=Z.I.fingerprint(m));s=root.sign(Z.message(c));return c,s,Z.fingerprint(c,s),e[0],e[1]
 m0=snap();a=seal188(0,A.ZERO,pe,m0);empty=store.read_bytes()
 def verify(c=a,minimum=0):return Z.verify(store,*c,rootpub,rootpub,pub,ledger,minimum)
 def advance(a,m,b):return Z.advance(store,(*a,m),b,rootpub,rootpub,pub,ledger,0)
 check('pending empty accepted',not verify()['required'])
 missing=seal188(1,a[2],re,m0);check('required absent rejected',reject(lambda:advance(a,m0,missing)))
 Z.I.retain(store,prior,pack(h3,m3),pub,ledger);m1=snap();b=seal188(1,a[2],re,m1)
 check('promotion with retained head',advance(a,m0,b)['required'])
 check('exact current verified',verify(b)['manifest']==m1)
 Z.I.retain(store,prior,pack(tc(m2,2,hw2[3]),m2),pub,ledger);m2heads=snap();c=seal188(2,b[2],re,m2heads)
 check('monotonic expansion',len(advance(b,m1,c)['manifest']['rows'])==2)
 check('skipped generation rejected',reject(lambda:advance(b,m1,seal188(3,b[2],re,m2heads))))
 check('wrong predecessor rejected',reject(lambda:advance(b,m1,seal188(2,a[2],re,m2heads))))
 de=exp(dict(re[0],generation=2,previous=re[2],required=False));check('signed downgrade rejected',reject(lambda:advance(b,m1,seal188(2,b[2],de,m2heads))))
 check('wrong pin rejected',reject(lambda:verify((*c[:2],'2'*64,*c[3:]))))
 saved=store.read_bytes()
 with sqlite3.connect(store) as conn:conn.execute('DELETE FROM heads WHERE digest=?',(next(r[0] for r in m2heads['rows'] if r[3]!=h3[3]),))
 check('inventory deletion rejected',reject(lambda:verify(c)))
 check('signed omission rejected',reject(lambda:advance(c,m2heads,seal188(3,c[2],re,snap()))))
 store.write_bytes(empty);check('minimum rejects stale anchor',reject(lambda:verify(a,2)))
 check('stale anchor accepts rollback',not verify(a)['required'],'gap')
 store.write_bytes(saved);check('restored exact inventory',verify(c)['manifest']==m2heads and store.read_bytes()==saved)
 check('evidence unchanged',before==[x.read_bytes() for x in (anchor,path,fp)])
 print(json.dumps(dict(generation=188,results=rows,authority='HOLD'),indent=2))
