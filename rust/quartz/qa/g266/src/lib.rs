//! G214 exclusive library mutation facade.
//! ```compile_fail
//! use quartz_g266::IntentGuard;
//! ```
//! ```compile_fail
//! use quartz_g266::append_custody;
//! ```
//! ```compile_fail
//! use quartz_g266::{Store, AnchoredSessions};
//! ```
//! ```compile_fail
//! use quartz_g266::Custodied;
//! ```

//! ```compile_fail
//! use quartz_g266::Sovereign;
//! ```

//! ```compile_fail
//! use quartz_g266::Directory;
//! ```

//! ```compile_fail
//! use quartz_g266::Pending;
//! let _ = Pending::reconcile_commit;
//! ```

#![allow(dead_code)]
mod internal {
//! G202 coherent cooperative observation candidate. .dlw
//! Receipt is a digest, not signed authority or proof of physical atomicity.
use ed25519_dalek::{Signature,VerifyingKey};
use sha2::{Digest as _,Sha256};
use std::{fs::{File,OpenOptions},io::{self,Read,Write,Seek,SeekFrom},path::Path};
pub type Hash=[u8;32];
const LIMIT:usize=768;
const MAX_RECORDS:usize=256;
const WIDTH:usize=129;
const MAX_FRAME:usize=1+2+MAX_RECORDS*WIDTH+64;
pub struct Evidence{pub witness:u8,pub journal:Vec<u8>,pub signature:[u8;64]}
#[derive(Debug,PartialEq,Eq)]pub enum Relation{Equal,Extension,Ancestor,Contradiction}
fn bad()->io::Error{io::Error::new(io::ErrorKind::InvalidData,"witness evidence denied")}
fn prefix(ledger:Hash,genesis:Hash,key:&VerifyingKey,journal:&[u8])->Hash{
 let mut h=Sha256::new();h.update(b"QUARTZ/G196/PREFIX\0");h.update(ledger);h.update(genesis);h.update(key.as_bytes());h.update(journal);h.finalize().into()
}
pub fn message(ledger:Hash,genesis:Hash,key:&VerifyingKey,journal:&[u8])->Vec<u8>{
 let mut m=b"QUARTZ/G197/WITNESS\0".to_vec();m.extend(ledger);m.extend(genesis);m.extend(key.as_bytes());m.extend(((journal.len()/WIDTH) as u16).to_be_bytes());m.extend(prefix(ledger,genesis,key,journal));m
}
pub fn relation(a:&[u8],b:&[u8])->Relation{
 if a==b{Relation::Equal}else if b.starts_with(a){Relation::Extension}else if a.starts_with(b){Relation::Ancestor}else{Relation::Contradiction}
}
fn journal_valid(ledger:Hash,genesis:Hash,key:&VerifyingKey,bytes:&[u8])->bool{
 if bytes.len()%WIDTH!=0||bytes.len()>MAX_RECORDS*WIDTH{return false}
 let mut head=genesis;let mut pending=None;
 for(i,r)in bytes.chunks_exact(WIDTH).enumerate(){
  let mut m=b"QUARTZ/G195\0".to_vec();m.extend(ledger);m.extend((i as u64).to_be_bytes());m.extend(&r[..65]);
  let sig:[u8;64]=r[65..].try_into().unwrap();
  if key.verify_strict(&m,&Signature::from_bytes(&sig)).is_err(){return false}
  let prev:Hash=r[1..33].try_into().unwrap();let next:Hash=r[33..65].try_into().unwrap();
  if prev!=head||next==head||next==[0;32]{return false}
  match(r[0],pending){(1,None)=>pending=Some(next),(2,Some(p))if p==next=>{head=next;pending=None},(3,Some(p))if p==next=>pending=None,_=>return false}
 }
 true
}
#[derive(Clone,Debug)]
pub struct Anchor{pub receipts:u16,pub digest:Hash,pub signature:[u8;64]}
fn archive_digest(rows:&[Evidence])->Hash{
 let mut h=Sha256::new();h.update(b"QUARTZ/G199/ARCHIVE\0");
 for e in rows{h.update([e.witness]);h.update(((e.journal.len()/WIDTH)as u16).to_be_bytes());h.update(&e.journal);h.update(e.signature);}
 h.finalize().into()
}
#[derive(Clone,Debug)]
pub struct JournalPin{pub records:u16,pub digest:Hash,pub signature:[u8;64]}
pub fn journal_pin_message(ledger:Hash,genesis:Hash,key:&VerifyingKey,n:u16,digest:Hash)->Vec<u8>{
 let mut m=b"QUARTZ/G196/CHECKPOINT\0".to_vec();m.extend(ledger);m.extend(genesis);m.extend(key.as_bytes());m.extend(n.to_be_bytes());m.extend(digest);m
}
pub struct Store{file:File,keys:[VerifyingKey;3],ledger:Hash,genesis:Hash,journal_key:VerifyingKey,rows:Vec<Evidence>,poisoned:bool}
impl Store{
 fn open_unpinned(path:&Path,keys:[VerifyingKey;3],ledger:Hash,genesis:Hash,journal_key:VerifyingKey)->io::Result<Self>{
  if ledger==[0;32]||genesis==[0;32]||journal_key.is_weak()||keys.iter().any(|k|k.is_weak()||*k==journal_key)||keys[0]==keys[1]||keys[0]==keys[2]||keys[1]==keys[2]{return Err(bad())}
  let file=OpenOptions::new().read(true).append(true).open(path)?;file.try_lock().map_err(io::Error::from)?;Self::replay(file,keys,ledger,genesis,journal_key)
 }
 fn replay(mut file:File,keys:[VerifyingKey;3],ledger:Hash,genesis:Hash,journal_key:VerifyingKey)->io::Result<Self>{
  file.seek(SeekFrom::Start(0))?;
  let mut s=Self{file,keys,ledger,genesis,journal_key,rows:Vec::new(),poisoned:false};
  loop{
   let mut h=[0;3];if s.file.read(&mut h[..1])?==0{break} s.file.read_exact(&mut h[1..])?;
   let n=u16::from_be_bytes([h[1],h[2]]) as usize;if n>MAX_RECORDS||s.rows.len()>=LIMIT{return Err(bad())}
   let mut journal=vec![0;n*WIDTH];s.file.read_exact(&mut journal)?;let mut signature=[0;64];s.file.read_exact(&mut signature)?;
   let e=Evidence{witness:h[0],journal,signature};s.validate(&e)?;s.rows.push(e);
  }Ok(s)
 }
 fn validate(&self,e:&Evidence)->io::Result<()>{
  let k=self.keys.get(e.witness as usize).ok_or_else(bad)?;
  if !journal_valid(self.ledger,self.genesis,&self.journal_key,&e.journal)||k.verify_strict(&message(self.ledger,self.genesis,&self.journal_key,&e.journal),&Signature::from_bytes(&e.signature)).is_err()||self.rows.iter().any(|r|r.witness==e.witness&&r.journal==e.journal){return Err(bad())}Ok(())
 }
 pub fn observe(&mut self,e:Evidence)->io::Result<()>{
  if self.poisoned||self.rows.len()>=LIMIT{return Err(bad())}self.validate(&e)?;
  let mut frame=Vec::with_capacity(MAX_FRAME);frame.push(e.witness);frame.extend(((e.journal.len()/WIDTH)as u16).to_be_bytes());frame.extend(&e.journal);frame.extend(e.signature);
  self.poisoned=true;self.file.write_all(&frame)?;self.file.sync_all()?;self.rows.push(e);self.poisoned=false;Ok(())
 }
 pub fn retained(&self)->usize{self.rows.len()}
 pub fn contradiction(&self)->bool{self.rows.iter().enumerate().any(|(i,a)|self.rows[..i].iter().any(|b|relation(&a.journal,&b.journal)==Relation::Contradiction))}
 fn qualifies(&self,journal:&[u8],minimum:u16)->bool{
  !self.poisoned&&self.rows.len()<LIMIT&&!self.contradiction()&&journal.len()%WIDTH==0&&journal.len()/WIDTH>=minimum as usize&&(0..3).all(|i|self.rows.iter().any(|e|e.witness==i&&e.journal==journal))
 }
 pub fn anchor_message(&self,n:u16,digest:Hash)->Vec<u8>{
  let mut m=b"QUARTZ/G199/ANCHOR\0".to_vec();m.extend(self.ledger);m.extend(self.genesis);m.extend(self.journal_key.as_bytes());for k in &self.keys{m.extend(k.as_bytes());}m.extend(n.to_be_bytes());m.extend(digest);m
 }
 pub fn checkpoint(&self,sign:impl FnOnce(&[u8])->[u8;64])->io::Result<Anchor>{
  if self.poisoned{return Err(bad())}
  let receipts=self.rows.len()as u16;let digest=archive_digest(&self.rows);
  Ok(Anchor{receipts,digest,signature:sign(&self.anchor_message(receipts,digest))})
 }
 fn anchor_valid(&self,key:&VerifyingKey,pin:&Anchor,minimum:u16)->bool{
  let n=pin.receipts as usize;
  !key.is_weak()&&*key!=self.journal_key&&!self.keys.contains(key)&&pin.receipts>=minimum&&n<=self.rows.len()&&archive_digest(&self.rows[..n])==pin.digest&&key.verify_strict(&self.anchor_message(pin.receipts,pin.digest),&Signature::from_bytes(&pin.signature)).is_ok()
 }
 pub fn open(path:&Path,keys:[VerifyingKey;3],ledger:Hash,genesis:Hash,journal_key:VerifyingKey,anchor_key:&VerifyingKey,pin:&Anchor,minimum:u16)->io::Result<Self>{
  let s=Self::open_unpinned(path,keys,ledger,genesis,journal_key)?;
  if !s.anchor_valid(anchor_key,pin,minimum){return Err(bad())}Ok(s)
 }
 pub fn admitted(&self,journal:&[u8],journal_key:&VerifyingKey,journal_pin:&JournalPin,journal_minimum:u16,archive_key:&VerifyingKey,archive_pin:&Anchor,archive_minimum:u16)->bool{
  let n=journal_pin.records as usize;
  // Both authority roles distinct from one another, writer and witnesses.
  if journal_key.is_weak()||*journal_key==self.journal_key||journal_key==archive_key||self.keys.contains(journal_key){return false}
  if n>MAX_RECORDS||journal_pin.records<journal_minimum||journal.len()!=n*WIDTH||n%2!=0{return false}
  if self.rows.iter().any(|e|!journal.starts_with(&e.journal)){return false}
  journal_key.verify_strict(&journal_pin_message(self.ledger,self.genesis,&self.journal_key,journal_pin.records,journal_pin.digest),&Signature::from_bytes(&journal_pin.signature)).is_ok()
  &&prefix(self.ledger,self.genesis,&self.journal_key,journal)==journal_pin.digest
  &&archive_pin.receipts as usize==self.rows.len()&&self.anchor_valid(archive_key,archive_pin,archive_minimum)
  &&self.qualifies(journal,journal_minimum)
 }
}
pub struct Trust<'a>{pub witnesses:[VerifyingKey;3],pub ledger:Hash,pub genesis:Hash,pub writer:VerifyingKey,pub journal_authority:&'a VerifyingKey,pub journal_pin:&'a JournalPin,pub journal_minimum:u16,pub archive_authority:&'a VerifyingKey,pub archive_pin:&'a Anchor,pub archive_minimum:u16}
#[derive(Debug,PartialEq,Eq)]
pub struct Observation{pub session:Hash,pub journal:Hash,pub archive:Hash,pub receipt:Hash}
fn read_bounded(file:&mut File,max:usize)->io::Result<Vec<u8>>{
 file.seek(SeekFrom::Start(0))?;let mut b=Vec::new();file.take((max+1)as u64).read_to_end(&mut b)?;if b.len()>max{return Err(bad())}Ok(b)
}
fn hash(b:&[u8])->Hash{Sha256::digest(b).into()}
fn replay_digest(rows:&[Evidence])->Hash{
 let mut h=Sha256::new();for e in rows{h.update([e.witness]);h.update(((e.journal.len()/WIDTH)as u16).to_be_bytes());h.update(&e.journal);h.update(e.signature);}h.finalize().into()
}
pub fn observe_pair(journal:&Path,archive:&Path,session:Hash,t:&Trust<'_>)->io::Result<Observation>{
 observe_inner(journal,archive,session,t,||Ok(()))
}
fn observe_inner(journal:&Path,archive:&Path,session:Hash,t:&Trust<'_>,between:impl FnOnce()->io::Result<()>)->io::Result<Observation>{
 if session==[0;32]||t.ledger==[0;32]||t.genesis==[0;32]||t.writer.is_weak()||t.witnesses.iter().any(|k|k.is_weak()||*k==t.writer)||t.witnesses[0]==t.witnesses[1]||t.witnesses[0]==t.witnesses[2]||t.witnesses[1]==t.witnesses[2]{return Err(bad())}
 let mut jf=File::open(journal)?;jf.try_lock_shared().map_err(io::Error::from)?;
 let mut af=File::open(archive)?;af.try_lock_shared().map_err(io::Error::from)?;
 let j=read_bounded(&mut jf,MAX_RECORDS*WIDTH)?;
 let a=read_bounded(&mut af,LIMIT*MAX_FRAME)?;
 let mut s=Store::replay(af,t.witnesses,t.ledger,t.genesis,t.writer)?;
 if replay_digest(&s.rows)!=hash(&a)||!s.admitted(&j,t.journal_authority,t.journal_pin,t.journal_minimum,t.archive_authority,t.archive_pin,t.archive_minimum){return Err(bad())}
 between()?;
 if read_bounded(&mut jf,MAX_RECORDS*WIDTH)?!=j||read_bounded(&mut s.file,LIMIT*MAX_FRAME)?!=a{return Err(bad())}
 let jh=hash(&j);let ah=hash(&a);
 let mut h=Sha256::new();h.update(b"QUARTZ/G202/OBSERVE\0");h.update(session);h.update(t.ledger);h.update(t.genesis);h.update(t.writer.as_bytes());for k in &t.witnesses{h.update(k.as_bytes())}h.update(t.journal_authority.as_bytes());h.update(t.archive_authority.as_bytes());h.update(jh);h.update(ah);h.update(t.journal_pin.records.to_be_bytes());h.update(t.journal_pin.digest);h.update(t.journal_pin.signature);h.update(t.journal_minimum.to_be_bytes());h.update(t.archive_pin.receipts.to_be_bytes());h.update(t.archive_pin.digest);h.update(t.archive_pin.signature);h.update(t.archive_minimum.to_be_bytes());
 Ok(Observation{session,journal:jh,archive:ah,receipt:h.finalize().into()})
}

// G203: signature binds all observation fields and the verifier's challenge.
pub struct SignedObservation{pub observation:Observation,pub signature:[u8;64]}
fn signed_message(o:&Observation,context:Hash)->Vec<u8>{
 let mut m=b"QUARTZ/G203/RECEIPT\0".to_vec();m.extend(context);m.extend(o.session);m.extend(o.journal);m.extend(o.archive);m.extend(o.receipt);m
}
pub struct Sessions{observer:VerifyingKey,context:Hash,issued:std::collections::BTreeSet<Hash>,used:std::collections::BTreeSet<Hash>}
impl Sessions{
 pub fn new(observer:VerifyingKey,t:&Trust<'_>)->io::Result<Self>{
 if observer.is_weak()||observer==t.writer||t.witnesses.contains(&observer)||observer==*t.journal_authority||observer==*t.archive_authority{return Err(bad())}
 let mut h=Sha256::new();h.update(b"QUARTZ/G203/CONTEXT\0");h.update(t.ledger);h.update(t.genesis);h.update(t.writer.as_bytes());for k in &t.witnesses{h.update(k.as_bytes())}h.update(t.journal_authority.as_bytes());h.update(t.archive_authority.as_bytes());h.update(observer.as_bytes());h.update(t.journal_pin.records.to_be_bytes());h.update(t.journal_pin.digest);h.update(t.journal_pin.signature);h.update(t.journal_minimum.to_be_bytes());h.update(t.archive_pin.receipts.to_be_bytes());h.update(t.archive_pin.digest);h.update(t.archive_pin.signature);h.update(t.archive_minimum.to_be_bytes());
 Ok(Self{observer,context:h.finalize().into(),issued:Default::default(),used:Default::default()})
 }
 // Caller supplies unpredictable challenge from a trusted source.
 pub fn issue(&mut self,session:Hash)->io::Result<()>{
 if session==[0;32]||self.issued.len()>=8192||!self.issued.insert(session){return Err(bad())}Ok(())
 }
 pub fn sign_observation(&self,journal:&Path,archive:&Path,session:Hash,t:&Trust<'_>,sign:impl FnOnce(&[u8])->[u8;64])->io::Result<SignedObservation>{
 if Self::new(self.observer,t)?.context!=self.context||!self.issued.contains(&session)||self.used.contains(&session){return Err(bad())}
 let observation=observe_pair(journal,archive,session,t)?;let signature=sign(&signed_message(&observation,self.context));
 self.observer.verify_strict(&signed_message(&observation,self.context),&Signature::from_bytes(&signature)).map_err(|_|bad())?;
 Ok(SignedObservation{observation,signature})
 }
 pub fn consume(&mut self,expected:Hash,r:&SignedObservation)->io::Result<()>{
 if expected!=r.observation.session||!self.issued.contains(&expected)||self.used.contains(&expected){return Err(bad())}
 self.observer.verify_strict(&signed_message(&r.observation,self.context),&Signature::from_bytes(&r.signature)).map_err(|_|bad())?;
 self.used.insert(expected);Ok(())
 }
}


const SESSION_WIDTH:usize=225;
const SESSION_LIMIT:usize=8192;
pub struct DurableSessions{file:File,inner:Sessions,authority:VerifyingKey,head:Hash,count:u64,poisoned:bool}
fn session_message(context:Hash,authority:&VerifyingKey,index:u64,head:Hash,body:&[u8])->Vec<u8>{
 let mut m=b"QUARTZ/G204/SESSION\0".to_vec();m.extend(context);m.extend(authority.as_bytes());m.extend(index.to_be_bytes());m.extend(head);m.extend(body);m
}
impl DurableSessions{
 pub fn open(path:&Path,observer:VerifyingKey,authority:VerifyingKey,t:&Trust<'_>)->io::Result<Self>{
 if authority.is_weak()||authority==observer||authority==t.writer||t.witnesses.contains(&authority)||authority==*t.journal_authority||authority==*t.archive_authority{return Err(bad())}
 let inner=Sessions::new(observer,t)?;
 let mut file=OpenOptions::new().read(true).append(true).open(path)?;file.try_lock().map_err(io::Error::from)?;
 let bytes=read_bounded(&mut file,2*SESSION_LIMIT*SESSION_WIDTH)?;
 if bytes.len()%SESSION_WIDTH!=0{return Err(bad())}
 let mut s=Self{file,inner,authority,head:[0;32],count:0,poisoned:false};
 for row in bytes.chunks_exact(SESSION_WIDTH){
 let sig:[u8;64]=row[161..].try_into().map_err(|_|bad())?;
 s.authority.verify_strict(&session_message(s.inner.context,&s.authority,s.count,s.head,&row[..161]),&Signature::from_bytes(&sig)).map_err(|_|bad())?;
 let id:Hash=row[1..33].try_into().map_err(|_|bad())?;
 match row[0]{
 1 if row[33..161].iter().all(|b|*b==0)=>s.inner.issue(id)?,
 2=>{let o=Observation{session:id,journal:row[33..65].try_into().unwrap(),archive:row[65..97].try_into().unwrap(),receipt:row[97..129].try_into().unwrap()};
 // Consumption record retains the digest of the verified observer signature.
 if !s.inner.issued.contains(&id)||s.inner.used.contains(&id)||row[129..161].iter().all(|b|*b==0){return Err(bad())}let _=o;s.inner.used.insert(id);},
 _=>return Err(bad())
 }
 s.head=hash(row);s.count+=1;
 }
 Ok(s)
 }
 fn append(&mut self,body:[u8;161],sign:impl FnOnce(&[u8])->[u8;64])->io::Result<()>{
 if self.poisoned||self.count>=2*SESSION_LIMIT as u64{return Err(bad())}
 let m=session_message(self.inner.context,&self.authority,self.count,self.head,&body);let sig=sign(&m);
 self.authority.verify_strict(&m,&Signature::from_bytes(&sig)).map_err(|_|bad())?;
 let mut row=[0;SESSION_WIDTH];row[..161].copy_from_slice(&body);row[161..].copy_from_slice(&sig);
 self.poisoned=true;self.file.write_all(&row)?;self.file.sync_all()?;self.head=hash(&row);self.count+=1;self.poisoned=false;Ok(())
 }
 pub fn issue(&mut self,id:Hash,sign:impl FnOnce(&[u8])->[u8;64])->io::Result<()>{
 if id==[0;32]||self.inner.issued.len()>=SESSION_LIMIT||self.inner.issued.contains(&id){return Err(bad())}
 let mut body=[0;161];body[0]=1;body[1..33].copy_from_slice(&id);self.append(body,sign)?;self.inner.issue(id)
 }
 pub fn sign_observation(&self,journal:&Path,archive:&Path,id:Hash,t:&Trust<'_>,sign:impl FnOnce(&[u8])->[u8;64])->io::Result<SignedObservation>{
 if self.poisoned{return Err(bad())}self.inner.sign_observation(journal,archive,id,t,sign)
 }
 pub fn consume(&mut self,id:Hash,r:&SignedObservation,sign:impl FnOnce(&[u8])->[u8;64])->io::Result<()>{
 if id!=r.observation.session||!self.inner.issued.contains(&id)||self.inner.used.contains(&id){return Err(bad())}
 self.inner.observer.verify_strict(&signed_message(&r.observation,self.inner.context),&Signature::from_bytes(&r.signature)).map_err(|_|bad())?;
 let mut body=[0;161];body[0]=2;body[1..33].copy_from_slice(&id);body[33..65].copy_from_slice(&r.observation.journal);body[65..97].copy_from_slice(&r.observation.archive);body[97..129].copy_from_slice(&r.observation.receipt);body[129..161].copy_from_slice(&hash(&r.signature));self.append(body,sign)?;self.inner.used.insert(id);Ok(())
 }
}

const ANCHORED_WIDTH:usize=257;
const ANCHORED_LIMIT:usize=8192;
pub struct AnchoredSessions{file:File,inner:Sessions,authority:VerifyingKey,head:Hash,count:u64,poisoned:bool,anchor_key:VerifyingKey}
fn anchored_message(context:Hash,authority:&VerifyingKey,index:u64,head:Hash,body:&[u8])->Vec<u8>{
 let mut m=b"QUARTZ/G205/SESSION\0".to_vec();m.extend(context);m.extend(authority.as_bytes());m.extend(index.to_be_bytes());m.extend(head);m.extend(body);m
}
pub struct SessionPin{pub count:u64,pub head:Hash,pub signature:[u8;64]}
pub fn session_pin_message(context:Hash,authority:&VerifyingKey,anchor:&VerifyingKey,count:u64,head:Hash)->Vec<u8>{
 let mut m=b"QUARTZ/G205/PIN\0".to_vec();m.extend(context);m.extend(authority.as_bytes());m.extend(anchor.as_bytes());m.extend(count.to_be_bytes());m.extend(head);m
}
impl AnchoredSessions{
 fn pin_message(&self,count:u64,head:Hash)->Vec<u8>{session_pin_message(self.inner.context,&self.authority,&self.anchor_key,count,head)}
 pub fn genesis_pin(observer:VerifyingKey,authority:&VerifyingKey,anchor:&VerifyingKey,t:&Trust<'_>,sign:impl FnOnce(&[u8])->[u8;64])->io::Result<SessionPin>{
 let context=Sessions::new(observer,t)?.context;let head=[0;32];let signature=sign(&session_pin_message(context,authority,anchor,0,head));Ok(SessionPin{count:0,head,signature})
 }
 pub fn checkpoint(&self,sign:impl FnOnce(&[u8])->[u8;64])->io::Result<SessionPin>{
 if self.poisoned{return Err(bad())}let signature=sign(&self.pin_message(self.count,self.head));self.anchor_key.verify_strict(&self.pin_message(self.count,self.head),&Signature::from_bytes(&signature)).map_err(|_|bad())?;Ok(SessionPin{count:self.count,head:self.head,signature})
 }

 pub fn open(path:&Path,observer:VerifyingKey,authority:VerifyingKey,t:&Trust<'_>,anchor_key:VerifyingKey,pin:&SessionPin,minimum:u64)->io::Result<Self>{
 if authority.is_weak()||authority==observer||authority==t.writer||t.witnesses.contains(&authority)||authority==*t.journal_authority||authority==*t.archive_authority{return Err(bad())}
 if anchor_key.is_weak()||anchor_key==authority||anchor_key==observer||anchor_key==t.writer||t.witnesses.contains(&anchor_key)||anchor_key==*t.journal_authority||anchor_key==*t.archive_authority{return Err(bad())}
 let inner=Sessions::new(observer,t)?;
 let mut file=OpenOptions::new().read(true).append(true).open(path)?;file.try_lock().map_err(io::Error::from)?;
 let bytes=read_bounded(&mut file,2*ANCHORED_LIMIT*ANCHORED_WIDTH)?;
 if bytes.len()%ANCHORED_WIDTH!=0{return Err(bad())}
 let mut s=Self{file,inner,authority,head:[0;32],count:0,poisoned:false,anchor_key};
 if pin.count<minimum||pin.count> (bytes.len()/ANCHORED_WIDTH) as u64{return Err(bad())}
 let pinned_head=if pin.count==0{[0;32]}else{hash(&bytes[(pin.count as usize-1)*ANCHORED_WIDTH..pin.count as usize*ANCHORED_WIDTH])};
 if pinned_head!=pin.head||s.anchor_key.verify_strict(&s.pin_message(pin.count,pin.head),&Signature::from_bytes(&pin.signature)).is_err(){return Err(bad())}
 for row in bytes.chunks_exact(ANCHORED_WIDTH){
 let sig:[u8;64]=row[193..].try_into().map_err(|_|bad())?;
 s.authority.verify_strict(&anchored_message(s.inner.context,&s.authority,s.count,s.head,&row[..193]),&Signature::from_bytes(&sig)).map_err(|_|bad())?;
 let id:Hash=row[1..33].try_into().map_err(|_|bad())?;
 match row[0]{
 1 if row[33..193].iter().all(|b|*b==0)=>s.inner.issue(id)?,
 2=>{let o=Observation{session:id,journal:row[33..65].try_into().unwrap(),archive:row[65..97].try_into().unwrap(),receipt:row[97..129].try_into().unwrap()};
 let observer_sig:[u8;64]=row[129..193].try_into().unwrap();
 if !s.inner.issued.contains(&id)||s.inner.used.contains(&id){return Err(bad())}
 s.inner.observer.verify_strict(&signed_message(&o,s.inner.context),&Signature::from_bytes(&observer_sig)).map_err(|_|bad())?;s.inner.used.insert(id);},
 _=>return Err(bad())
 }
 s.head=hash(row);s.count+=1;
 }
 Ok(s)
 }
 fn append(&mut self,body:[u8;193],sign:impl FnOnce(&[u8])->[u8;64])->io::Result<()>{
 if self.poisoned||self.count>=2*ANCHORED_LIMIT as u64{return Err(bad())}
 let m=anchored_message(self.inner.context,&self.authority,self.count,self.head,&body);let sig=sign(&m);
 self.authority.verify_strict(&m,&Signature::from_bytes(&sig)).map_err(|_|bad())?;
 let mut row=[0;ANCHORED_WIDTH];row[..193].copy_from_slice(&body);row[193..].copy_from_slice(&sig);
 self.poisoned=true;self.file.write_all(&row)?;self.file.sync_all()?;self.head=hash(&row);self.count+=1;self.poisoned=false;Ok(())
 }
 pub fn issue(&mut self,id:Hash,sign:impl FnOnce(&[u8])->[u8;64])->io::Result<()>{
 if id==[0;32]||self.inner.issued.len()>=ANCHORED_LIMIT||self.inner.issued.contains(&id){return Err(bad())}
 let mut body=[0;193];body[0]=1;body[1..33].copy_from_slice(&id);self.append(body,sign)?;self.inner.issue(id)
 }
 pub fn sign_observation(&self,journal:&Path,archive:&Path,id:Hash,t:&Trust<'_>,sign:impl FnOnce(&[u8])->[u8;64])->io::Result<SignedObservation>{
 if self.poisoned{return Err(bad())}self.inner.sign_observation(journal,archive,id,t,sign)
 }
 pub fn consume(&mut self,id:Hash,r:&SignedObservation,sign:impl FnOnce(&[u8])->[u8;64])->io::Result<()>{
 if id!=r.observation.session||!self.inner.issued.contains(&id)||self.inner.used.contains(&id){return Err(bad())}
 self.inner.observer.verify_strict(&signed_message(&r.observation,self.inner.context),&Signature::from_bytes(&r.signature)).map_err(|_|bad())?;
 let mut body=[0;193];body[0]=2;body[1..33].copy_from_slice(&id);body[33..65].copy_from_slice(&r.observation.journal);body[65..97].copy_from_slice(&r.observation.archive);body[97..129].copy_from_slice(&r.observation.receipt);body[129..193].copy_from_slice(&r.signature);self.append(body,sign)?;self.inner.used.insert(id);Ok(())
 }
}



#[derive(Debug,PartialEq,Eq)]
pub enum Disposition{Unknown,Issued,Quarantined,Acknowledged}
pub struct Quarantine{inner:AnchoredSessions,pinned:u64,consumed:std::collections::BTreeMap<Hash,u64>}
impl Quarantine{
 pub fn open(path:&Path,observer:VerifyingKey,authority:VerifyingKey,t:&Trust<'_>,anchor:VerifyingKey,pin:&SessionPin,minimum:u64)->io::Result<Self>{
 let mut inner=AnchoredSessions::open(path,observer,authority,t,anchor,pin,minimum)?;
 let bytes=read_bounded(&mut inner.file,2*ANCHORED_LIMIT*ANCHORED_WIDTH)?;
 if bytes.len()!=inner.count as usize*ANCHORED_WIDTH{return Err(bad())}
 let mut consumed=std::collections::BTreeMap::new();
 for(i,row)in bytes.chunks_exact(ANCHORED_WIDTH).enumerate(){if row[0]==2{consumed.insert(row[1..33].try_into().map_err(|_|bad())?,i as u64+1);}}
 if consumed.len()!=inner.inner.used.len(){return Err(bad())}
 Ok(Self{inner,pinned:pin.count,consumed})
 }
 pub fn disposition(&self,id:Hash)->io::Result<Disposition>{
 if self.inner.poisoned{return Err(bad())}
 Ok(match self.consumed.get(&id){Some(n) if *n<=self.pinned=>Disposition::Acknowledged,Some(_)=>Disposition::Quarantined,None if self.inner.inner.issued.contains(&id)=>Disposition::Issued,None=>Disposition::Unknown})
 }
 pub fn issue(&mut self,id:Hash,sign:impl FnOnce(&[u8])->[u8;64])->io::Result<()>{
 if self.pinned!=self.inner.count{return Err(bad())}self.inner.issue(id,sign)
 }
 pub fn sign_observation(&self,journal:&Path,archive:&Path,id:Hash,t:&Trust<'_>,sign:impl FnOnce(&[u8])->[u8;64])->io::Result<SignedObservation>{
 if self.pinned!=self.inner.count{return Err(bad())}self.inner.sign_observation(journal,archive,id,t,sign)
 }
 pub fn consume_local(&mut self,id:Hash,r:&SignedObservation,sign:impl FnOnce(&[u8])->[u8;64])->io::Result<Disposition>{
 if self.pinned!=self.inner.count{return Err(bad())}
 self.inner.consume(id,r,sign)?;self.consumed.insert(id,self.inner.count);Ok(Disposition::Quarantined)
 }
 pub fn candidate(&self,sign:impl FnOnce(&[u8])->[u8;64])->io::Result<SessionPin>{self.inner.checkpoint(sign)}
 // This accepts a signed pin, not proof of remote storage or custody.
 pub fn acknowledge(&mut self,pin:&SessionPin)->io::Result<()>{
 if self.inner.poisoned||pin.count!=self.inner.count||pin.count<self.pinned||pin.head!=self.inner.head{return Err(bad())}
 self.inner.anchor_key.verify_strict(&self.inner.pin_message(pin.count,pin.head),&Signature::from_bytes(&pin.signature)).map_err(|_|bad())?;
 self.pinned=pin.count;Ok(())
 }
}


#[derive(Clone,Debug)]
pub struct CustodyReceipt{pub predecessor:Hash,pub count:u64,pub head:Hash,pub signature:[u8;64]}
pub struct Custodied{q:Quarantine,custodian:VerifyingKey,tip:Hash}
fn custody_message(context:Hash,custodian:&VerifyingKey,pin:&SessionPin,previous:Hash)->Vec<u8>{
 let mut m=b"QUARTZ/G207/CUSTODY\0".to_vec();m.extend(context);m.extend(custodian.as_bytes());m.extend(previous);m.extend(pin.count.to_be_bytes());m.extend(pin.head);m.extend(pin.signature);m
}
fn custody_digest(r:&CustodyReceipt)->Hash{
 let mut h=Sha256::new();h.update(b"QUARTZ/G207/RECEIPT\0");h.update(r.predecessor);h.update(r.count.to_be_bytes());h.update(r.head);h.update(r.signature);h.finalize().into()
}
impl Custodied{
 pub fn open(path:&Path,observer:VerifyingKey,authority:VerifyingKey,t:&Trust<'_>,anchor:VerifyingKey,pin:&SessionPin,minimum:u64,custodian:VerifyingKey,receipt:&CustodyReceipt,expected_receipt:Hash)->io::Result<Self>{
 if custodian.is_weak()||custodian==observer||custodian==authority||custodian==anchor||custodian==t.writer||t.witnesses.contains(&custodian)||custodian==*t.journal_authority||custodian==*t.archive_authority{return Err(bad())}
 let q=Quarantine::open(path,observer,authority,t,anchor,pin,minimum)?;
 if receipt.count!=pin.count||receipt.head!=pin.head||custody_digest(receipt)!=expected_receipt{return Err(bad())}
 custodian.verify_strict(&custody_message(q.inner.inner.context,&custodian,pin,receipt.predecessor),&Signature::from_bytes(&receipt.signature)).map_err(|_|bad())?;
 Ok(Self{q,custodian,tip:expected_receipt})
 }
 pub fn receipt_message(&self,pin:&SessionPin)->io::Result<Vec<u8>>{
 if self.q.inner.poisoned||pin.count!=self.q.inner.count||pin.count!=self.q.pinned+1||pin.head!=self.q.inner.head{return Err(bad())}
 self.q.inner.anchor_key.verify_strict(&self.q.inner.pin_message(pin.count,pin.head),&Signature::from_bytes(&pin.signature)).map_err(|_|bad())?;
 Ok(custody_message(self.q.inner.inner.context,&self.custodian,pin,self.tip))
 }
 pub fn acknowledge(&mut self,pin:&SessionPin,r:&CustodyReceipt)->io::Result<Hash>{
 let message=self.receipt_message(pin)?;
 if r.predecessor!=self.tip||r.count!=pin.count||r.head!=pin.head{return Err(bad())}
 self.custodian.verify_strict(&message,&Signature::from_bytes(&r.signature)).map_err(|_|bad())?;
 self.q.acknowledge(pin)?;self.tip=custody_digest(r);Ok(self.tip)
 }
 pub fn issue(&mut self,id:Hash,sign:impl FnOnce(&[u8])->[u8;64])->io::Result<()>{self.q.issue(id,sign)}
 pub fn sign_observation(&self,journal:&Path,archive:&Path,id:Hash,t:&Trust<'_>,sign:impl FnOnce(&[u8])->[u8;64])->io::Result<SignedObservation>{self.q.sign_observation(journal,archive,id,t,sign)}
 pub fn consume_local(&mut self,id:Hash,r:&SignedObservation,sign:impl FnOnce(&[u8])->[u8;64])->io::Result<Disposition>{self.q.consume_local(id,r,sign)}
 pub fn candidate(&self,sign:impl FnOnce(&[u8])->[u8;64])->io::Result<SessionPin>{self.q.candidate(sign)}
 pub fn disposition(&self,id:Hash)->io::Result<Disposition>{self.q.disposition(id)}
}
pub fn receipt_digest(r:&CustodyReceipt)->Hash{custody_digest(r)}
pub fn genesis_custody_message(observer:VerifyingKey,t:&Trust<'_>,custodian:&VerifyingKey,pin:&SessionPin)->io::Result<Vec<u8>>{
 if pin.count!=0||pin.head!=[0;32]{return Err(bad())}
 Ok(custody_message(Sessions::new(observer,t)?.context,custodian,pin,[0;32]))
}


pub const CUSTODY_CHAIN_LIMIT:usize=2*ANCHORED_LIMIT+1;
pub struct CustodyEntry{pub pin:SessionPin,pub receipt:CustodyReceipt}
#[derive(Debug,PartialEq,Eq)]
pub struct ChainReport{pub acknowledged:u64,pub local_records:u64,pub tip:Hash,pub unanchored:u64}
/// Read-only verification over one bounded immutable byte capture.
/// Caller supplies the trusted tip and minimum; this does not discover freshness.
pub fn replay_custody(bytes:&[u8],entries:&[CustodyEntry],observer:VerifyingKey,authority:VerifyingKey,t:&Trust<'_>,anchor:VerifyingKey,custodian:VerifyingKey,expected_tip:Hash,minimum:u64)->io::Result<ChainReport>{
 let roles=[t.writer,t.witnesses[0],t.witnesses[1],t.witnesses[2],*t.journal_authority,*t.archive_authority,observer,authority,anchor,custodian];
 if roles.iter().enumerate().any(|(i,k)|k.is_weak()||roles[..i].contains(k))||t.ledger==[0;32]||t.genesis==[0;32]{return Err(bad())}
 if bytes.len()>2*ANCHORED_LIMIT*ANCHORED_WIDTH||bytes.len()%ANCHORED_WIDTH!=0||entries.is_empty()||entries.len()>CUSTODY_CHAIN_LIMIT{return Err(bad())}
 let local=(bytes.len()/ANCHORED_WIDTH)as u64;let acknowledged=(entries.len()-1)as u64;
 if acknowledged<minimum||acknowledged>local||local-acknowledged>1{return Err(bad())}
 let mut state=Sessions::new(observer,t)?;let mut head=[0;32];let mut tip=[0;32];
 for i in 0..=local as usize{
 if i>0{
 let row=&bytes[(i-1)*ANCHORED_WIDTH..i*ANCHORED_WIDTH];let sig:[u8;64]=row[193..].try_into().map_err(|_|bad())?;
 authority.verify_strict(&anchored_message(state.context,&authority,(i-1)as u64,head,&row[..193]),&Signature::from_bytes(&sig)).map_err(|_|bad())?;
 let id:Hash=row[1..33].try_into().unwrap();
 match row[0]{
 1 if row[33..193].iter().all(|b|*b==0)=>state.issue(id)?,
 2=>{let observation=Observation{session:id,journal:row[33..65].try_into().unwrap(),archive:row[65..97].try_into().unwrap(),receipt:row[97..129].try_into().unwrap()};let signature=row[129..193].try_into().unwrap();state.consume(id,&SignedObservation{observation,signature})?;},
 _=>return Err(bad())
 }
 head=hash(row);
 }
 if let Some(e)=entries.get(i){
 if e.pin.count!=i as u64||e.pin.head!=head||e.receipt.count!=e.pin.count||e.receipt.head!=head||e.receipt.predecessor!=tip{return Err(bad())}
 anchor.verify_strict(&session_pin_message(state.context,&authority,&anchor,e.pin.count,head),&Signature::from_bytes(&e.pin.signature)).map_err(|_|bad())?;
 custodian.verify_strict(&custody_message(state.context,&custodian,&e.pin,tip),&Signature::from_bytes(&e.receipt.signature)).map_err(|_|bad())?;
 tip=custody_digest(&e.receipt);
 }
 }
 if tip!=expected_tip{return Err(bad())}
 Ok(ChainReport{acknowledged,local_records:local,tip,unanchored:local-acknowledged})
}


pub const CUSTODY_WIDTH:usize=200;
// Canonical frame: count(8), head(32), checkpoint signature(64),
// predecessor receipt digest(32), custody signature(64).
pub fn encode_custody(e:&CustodyEntry)->io::Result<[u8;CUSTODY_WIDTH]>{
 if e.pin.count!=e.receipt.count||e.pin.head!=e.receipt.head{return Err(bad())}
 let mut b=[0;CUSTODY_WIDTH];b[..8].copy_from_slice(&e.pin.count.to_be_bytes());b[8..40].copy_from_slice(&e.pin.head);b[40..104].copy_from_slice(&e.pin.signature);b[104..136].copy_from_slice(&e.receipt.predecessor);b[136..].copy_from_slice(&e.receipt.signature);Ok(b)
}
pub fn decode_custody(bytes:&[u8])->io::Result<Vec<CustodyEntry>>{
 if bytes.is_empty()||bytes.len()%CUSTODY_WIDTH!=0||bytes.len()>CUSTODY_CHAIN_LIMIT*CUSTODY_WIDTH{return Err(bad())}
 let mut entries=Vec::with_capacity(bytes.len()/CUSTODY_WIDTH);
 for (i,b) in bytes.chunks_exact(CUSTODY_WIDTH).enumerate(){
 let count=u64::from_be_bytes(b[..8].try_into().unwrap());if count!=i as u64{return Err(bad())}
 let head:Hash=b[8..40].try_into().unwrap();
 entries.push(CustodyEntry{pin:SessionPin{count,head,signature:b[40..104].try_into().unwrap()},receipt:CustodyReceipt{count,head,predecessor:b[104..136].try_into().unwrap(),signature:b[136..].try_into().unwrap()}});
 }
 Ok(entries)
}
pub struct ArchiveTrust<'a>{pub observer:VerifyingKey,pub authority:VerifyingKey,pub trust:&'a Trust<'a>,pub anchor:VerifyingKey,pub custodian:VerifyingKey}
impl ArchiveTrust<'_>{
 fn replay(&self,sessions:&[u8],archive:&[u8],tip:Hash,min:u64)->io::Result<ChainReport>{
 let entries=decode_custody(archive)?;replay_custody(sessions,&entries,self.observer,self.authority,self.trust,self.anchor,self.custodian,tip,min)
 }
}
pub fn recover_archive(session_path:&Path,archive_path:&Path,t:&ArchiveTrust<'_>,tip:Hash,min:u64)->io::Result<ChainReport>{
 let mut s=File::open(session_path)?;s.try_lock_shared().map_err(io::Error::from)?;
 let mut a=File::open(archive_path)?;a.try_lock_shared().map_err(io::Error::from)?;
 let sb=read_bounded(&mut s,2*ANCHORED_LIMIT*ANCHORED_WIDTH)?;
 let ab=read_bounded(&mut a,CUSTODY_CHAIN_LIMIT*CUSTODY_WIDTH)?;
 let report=t.replay(&sb,&ab,tip,min)?;
 if read_bounded(&mut s,2*ANCHORED_LIMIT*ANCHORED_WIDTH)?!=sb||read_bounded(&mut a,CUSTODY_CHAIN_LIMIT*CUSTODY_WIDTH)?!=ab{return Err(bad())}Ok(report)
}
/// Append a single authenticated entry. Previous tip and minimum are external trust inputs.
/// Empty archive initialization requires a valid genesis entry and zero previous tip.
pub fn append_custody(session_path:&Path,archive_path:&Path,t:&ArchiveTrust<'_>,previous:Hash,minimum:u64,entry:&CustodyEntry)->io::Result<ChainReport>{
 let mut s=File::open(session_path)?;s.try_lock_shared().map_err(io::Error::from)?;
 let mut a=OpenOptions::new().read(true).append(true).open(archive_path)?;a.try_lock().map_err(io::Error::from)?;
 let sb=read_bounded(&mut s,2*ANCHORED_LIMIT*ANCHORED_WIDTH)?;
 let ab=read_bounded(&mut a,CUSTODY_CHAIN_LIMIT*CUSTODY_WIDTH)?;
 if ab.is_empty(){if previous!=[0;32]||minimum!=0||entry.pin.count!=0{return Err(bad())}}
 else{let old=t.replay(&sb,&ab,previous,minimum)?;if old.unanchored!=1||entry.pin.count!=old.acknowledged+1{return Err(bad())}}
 if ab.len()>=CUSTODY_CHAIN_LIMIT*CUSTODY_WIDTH||entry.receipt.predecessor!=previous{return Err(bad())}
 let frame=encode_custody(entry)?;let mut next=ab.clone();next.extend(frame);
 let report=t.replay(&sb,&next,custody_digest(&entry.receipt),minimum)?;
 if report.unanchored!=0||read_bounded(&mut s,2*ANCHORED_LIMIT*ANCHORED_WIDTH)?!=sb||read_bounded(&mut a,CUSTODY_CHAIN_LIMIT*CUSTODY_WIDTH)?!=ab{return Err(bad())}
 a.write_all(&frame)?;a.sync_all()?;
 if read_bounded(&mut a,CUSTODY_CHAIN_LIMIT*CUSTODY_WIDTH)?!=next{return Err(bad())}
 Ok(report)
}


#[derive(Clone,Debug)]
pub struct TransactionIntent{pub session:Hash,pub count:u64,pub prior_tip:Hash,pub next_tip:Hash,pub before_session:Hash,pub after_session:Hash,pub before_archive:Hash,pub after_archive:Hash,pub signature:[u8;64]}
#[derive(Debug,PartialEq,Eq)]
pub enum RecoveryClass{Prepared,SessionOnly,LocalComplete,Published,Quarantine}
fn intent_message(t:&ArchiveTrust<'_>,i:&TransactionIntent)->io::Result<Vec<u8>>{
 let context=Sessions::new(t.observer,t.trust)?.context;
 let mut m=b"QUARTZ/G211/INTENT\0".to_vec();m.extend(context);m.extend(t.authority.as_bytes());m.extend(t.anchor.as_bytes());m.extend(t.custodian.as_bytes());m.extend(i.session);m.extend(i.count.to_be_bytes());m.extend(i.prior_tip);m.extend(i.next_tip);m.extend(i.before_session);m.extend(i.after_session);m.extend(i.before_archive);m.extend(i.after_archive);Ok(m)
}
pub fn prepare_intent(t:&ArchiveTrust<'_>,before_s:&[u8],after_s:&[u8],before_a:&[u8],after_a:&[u8],prior:Hash,next:Hash,sign:impl FnOnce(&[u8])->[u8;64])->io::Result<TransactionIntent>{
 let old=t.replay(before_s,before_a,prior,0)?;let new=t.replay(after_s,after_a,next,old.acknowledged+1)?;
 if old.unanchored!=0||new.unanchored!=0||new.acknowledged!=old.acknowledged+1||after_s.len()!=before_s.len()+ANCHORED_WIDTH||!after_s.starts_with(before_s)||after_a.len()!=before_a.len()+CUSTODY_WIDTH||!after_a.starts_with(before_a){return Err(bad())}
 let mut i=TransactionIntent{session:after_s[before_s.len()+1..before_s.len()+33].try_into().unwrap(),count:new.acknowledged,prior_tip:prior,next_tip:next,before_session:hash(before_s),after_session:hash(after_s),before_archive:hash(before_a),after_archive:hash(after_a),signature:[0;64]};
 let m=intent_message(t,&i)?;i.signature=sign(&m);t.authority.verify_strict(&m,&Signature::from_bytes(&i.signature)).map_err(|_|bad())?;Ok(i)
}
/// Evidence classification only: no automatic retry, repair or write.
/// Published tip is supplied by the caller from a trusted external source.
pub fn classify_transaction(t:&ArchiveTrust<'_>,i:&TransactionIntent,s:&[u8],a:&[u8],published:Hash)->io::Result<RecoveryClass>{
 t.authority.verify_strict(&intent_message(t,i)?,&Signature::from_bytes(&i.signature)).map_err(|_|bad())?;
 if i.count==0||i.count>2*ANCHORED_LIMIT as u64||s.len()>2*ANCHORED_LIMIT*ANCHORED_WIDTH||a.len()>CUSTODY_CHAIN_LIMIT*CUSTODY_WIDTH{return Ok(RecoveryClass::Quarantine)}
 let sh=hash(s);let ah=hash(a);
 let before_s=sh==i.before_session;let after_s=sh==i.after_session;let before_a=ah==i.before_archive;let after_a=ah==i.after_archive;
 let (tip,min,class)=if published==i.prior_tip&&before_s&&before_a{(i.prior_tip,i.count-1,RecoveryClass::Prepared)}
 else if published==i.prior_tip&&after_s&&before_a{(i.prior_tip,i.count-1,RecoveryClass::SessionOnly)}
 else if published==i.prior_tip&&after_s&&after_a{(i.next_tip,i.count,RecoveryClass::LocalComplete)}
 else if published==i.next_tip&&after_s&&after_a{(i.next_tip,i.count,RecoveryClass::Published)}
 else{return Ok(RecoveryClass::Quarantine)};
 let report=match t.replay(s,a,tip,min){Ok(r)=>r,Err(_)=>return Ok(RecoveryClass::Quarantine)};
 let expected_pending=if class==RecoveryClass::SessionOnly{1}else{0};
 if report.acknowledged!=min||report.unanchored!=expected_pending{return Ok(RecoveryClass::Quarantine)}
 if after_s&&s[s.len()-ANCHORED_WIDTH+1..s.len()-ANCHORED_WIDTH+33]!=i.session{return Ok(RecoveryClass::Quarantine)}
 Ok(class)
}


pub const INTENT_WIDTH:usize=296;
pub const INTENT_LIMIT:usize=2*ANCHORED_LIMIT;
pub fn encode_intent(i:&TransactionIntent)->[u8;INTENT_WIDTH]{
 let mut b=[0;INTENT_WIDTH];b[..32].copy_from_slice(&i.session);b[32..40].copy_from_slice(&i.count.to_be_bytes());for (n,h) in [i.prior_tip,i.next_tip,i.before_session,i.after_session,i.before_archive,i.after_archive].iter().enumerate(){b[40+n*32..72+n*32].copy_from_slice(h)}b[232..].copy_from_slice(&i.signature);b
}
pub fn decode_intent(b:&[u8])->io::Result<TransactionIntent>{
 if b.len()!=INTENT_WIDTH{return Err(bad())}
 Ok(TransactionIntent{session:b[..32].try_into().unwrap(),count:u64::from_be_bytes(b[32..40].try_into().unwrap()),prior_tip:b[40..72].try_into().unwrap(),next_tip:b[72..104].try_into().unwrap(),before_session:b[104..136].try_into().unwrap(),after_session:b[136..168].try_into().unwrap(),before_archive:b[168..200].try_into().unwrap(),after_archive:b[200..232].try_into().unwrap(),signature:b[232..].try_into().unwrap()})
}
fn replay_intents(t:&ArchiveTrust<'_>,b:&[u8])->io::Result<Vec<TransactionIntent>>{
 if b.len()>INTENT_WIDTH*INTENT_LIMIT||b.len()%INTENT_WIDTH!=0{return Err(bad())}
 let mut rows:Vec<TransactionIntent>=Vec::new();
 for frame in b.chunks_exact(INTENT_WIDTH){
 let i=decode_intent(frame)?;
 t.authority.verify_strict(&intent_message(t,&i)?,&Signature::from_bytes(&i.signature)).map_err(|_|bad())?;
 if i.count!=rows.len()as u64+1||i.session==[0;32]{return Err(bad())}
 if let Some(p)=rows.last(){if i.prior_tip!=p.next_tip||i.before_session!=p.after_session||i.before_archive!=p.after_archive{return Err(bad())}}
 rows.push(i);
 }Ok(rows)
}
/// Guarded writer owns all three cooperating file locks in session/archive/intent order.
/// The external tip is a trusted caller input; no automatic recovery writes.
pub struct IntentGuard{receipt_lease:Option<ReceiptLease>,identity:Option<Identity>,session:File,archive:File,intents:File,base_s:Vec<u8>,base_a:Vec<u8>,base_i:Vec<u8>,intent:TransactionIntent,session_frame:[u8;ANCHORED_WIDTH],archive_frame:[u8;CUSTODY_WIDTH]}
impl IntentGuard{
 pub fn prepare(session:&Path,archive:&Path,intents:&Path,t:&ArchiveTrust<'_>,published:Hash,minimum:u64,session_frame:[u8;ANCHORED_WIDTH],archive_frame:[u8;CUSTODY_WIDTH],next:Hash,sign:impl FnOnce(&[u8])->[u8;64])->io::Result<Self>{
 Self::prepare_checked(session,archive,intents,t,published,minimum,session_frame,archive_frame,next,sign,None,None,|_,_|Ok(()))
 }
 fn prepare_checked(session:&Path,archive:&Path,intents:&Path,t:&ArchiveTrust<'_>,published:Hash,minimum:u64,session_frame:[u8;ANCHORED_WIDTH],archive_frame:[u8;CUSTODY_WIDTH],next:Hash,sign:impl FnOnce(&[u8])->[u8;64],identity:Option<Identity>,mut receipt_lease:Option<ReceiptLease>,check:impl FnOnce(&[u8],&[u8])->io::Result<()>)->io::Result<Self>{
 let mut s=if let Some(id)=&identity{open_child(&id.held[0],GENESIS_FILES[1],true)?}else{OpenOptions::new().read(true).append(true).open(session)?};s.try_lock().map_err(io::Error::from)?;
 let mut a=if let Some(id)=&identity{open_child(&id.held[0],GENESIS_FILES[2],true)?}else{OpenOptions::new().read(true).append(true).open(archive)?};a.try_lock().map_err(io::Error::from)?;
 let mut f=if let Some(id)=&identity{open_child(&id.held[0],GENESIS_FILES[3],true)?}else{OpenOptions::new().read(true).append(true).open(intents)?};f.try_lock().map_err(io::Error::from)?;
 if let Some(id)=&identity{id.match_writers(&s,&a,&f)?;}
 let sb=read_bounded(&mut s,2*ANCHORED_LIMIT*ANCHORED_WIDTH)?;let ab=read_bounded(&mut a,CUSTODY_CHAIN_LIMIT*CUSTODY_WIDTH)?;let mut ib=read_bounded(&mut f,INTENT_LIMIT*INTENT_WIDTH)?;
 check(&ib,&ab)?;let rows=replay_intents(t,&ib)?;let old=t.replay(&sb,&ab,published,minimum)?;
 if old.unanchored!=0||old.acknowledged!=rows.len()as u64||rows.len()>=INTENT_LIMIT{return Err(bad())}
 if let Some(last)=rows.last(){if classify_transaction(t,last,&sb,&ab,published)?!=RecoveryClass::Published{return Err(bad())}}
 let mut ns=sb.clone();ns.extend(session_frame);let mut na=ab.clone();na.extend(archive_frame);
 if let Some(lease)=&mut receipt_lease{lease.validate()?;}
 let intent=prepare_intent(t,&sb,&ns,&ab,&na,published,next,sign)?;
 if read_bounded(&mut s,2*ANCHORED_LIMIT*ANCHORED_WIDTH)?!=sb||read_bounded(&mut a,CUSTODY_CHAIN_LIMIT*CUSTODY_WIDTH)?!=ab||read_bounded(&mut f,INTENT_LIMIT*INTENT_WIDTH)?!=ib{return Err(bad())}
 if let Some(id)=&identity{id.match_writers(&s,&a,&f)?;}
 if let Some(lease)=&mut receipt_lease{lease.validate()?;}
 let frame=encode_intent(&intent);f.write_all(&frame)?;f.sync_all()?;ib.extend(frame);
 if read_bounded(&mut f,INTENT_LIMIT*INTENT_WIDTH)?!=ib{return Err(bad())}
 Ok(Self{receipt_lease,identity,session:s,archive:a,intents:f,base_s:sb,base_a:ab,base_i:ib,intent,session_frame,archive_frame})
 }
 pub fn commit(self)->io::Result<TransactionIntent>{self.commit_inner(|_|Ok(()))}
 fn commit_inner(mut self,interrupt:impl Fn(u8)->io::Result<()>)->io::Result<TransactionIntent>{
 if read_bounded(&mut self.session,2*ANCHORED_LIMIT*ANCHORED_WIDTH)?!=self.base_s||read_bounded(&mut self.archive,CUSTODY_CHAIN_LIMIT*CUSTODY_WIDTH)?!=self.base_a||read_bounded(&mut self.intents,INTENT_LIMIT*INTENT_WIDTH)?!=self.base_i{return Err(bad())}
 if let Some(id)=&self.identity{id.match_writers(&self.session,&self.archive,&self.intents)?;}
 interrupt(0)?;if let Some(lease)=&mut self.receipt_lease{lease.validate()?;}
 self.session.write_all(&self.session_frame)?;interrupt(1)?;self.session.sync_all()?;interrupt(2)?;
 self.base_s.extend(self.session_frame);if read_bounded(&mut self.session,2*ANCHORED_LIMIT*ANCHORED_WIDTH)?!=self.base_s{return Err(bad())}
 if let Some(id)=&self.identity{id.match_writers(&self.session,&self.archive,&self.intents)?;}
 if let Some(lease)=&mut self.receipt_lease{lease.validate()?;}
 self.archive.write_all(&self.archive_frame)?;interrupt(3)?;self.archive.sync_all()?;interrupt(4)?;
 self.base_a.extend(self.archive_frame);
 if read_bounded(&mut self.session,2*ANCHORED_LIMIT*ANCHORED_WIDTH)?!=self.base_s||read_bounded(&mut self.archive,CUSTODY_CHAIN_LIMIT*CUSTODY_WIDTH)?!=self.base_a||read_bounded(&mut self.intents,INTENT_LIMIT*INTENT_WIDTH)?!=self.base_i{return Err(bad())}
 if let Some(id)=&self.identity{id.match_writers(&self.session,&self.archive,&self.intents)?;}
 if let Some(lease)=&mut self.receipt_lease{lease.validate()?;}
 Ok(self.intent)
 }
}
pub fn recover_intent(session:&Path,archive:&Path,intents:&Path,t:&ArchiveTrust<'_>,published:Hash,minimum:u64)->io::Result<RecoveryClass>{
 let mut s=File::open(session)?;s.try_lock_shared().map_err(io::Error::from)?;
 let mut a=File::open(archive)?;a.try_lock_shared().map_err(io::Error::from)?;
 let mut f=File::open(intents)?;f.try_lock_shared().map_err(io::Error::from)?;
 let sb=read_bounded(&mut s,2*ANCHORED_LIMIT*ANCHORED_WIDTH)?;let ab=read_bounded(&mut a,CUSTODY_CHAIN_LIMIT*CUSTODY_WIDTH)?;let ib=read_bounded(&mut f,INTENT_LIMIT*INTENT_WIDTH)?;
 let rows=replay_intents(t,&ib)?;let i=rows.last().ok_or_else(bad)?;
 let result=if i.count<minimum||i.count==minimum&&published!=i.next_tip{RecoveryClass::Quarantine}else{classify_transaction(t,i,&sb,&ab,published)?};
 if read_bounded(&mut s,2*ANCHORED_LIMIT*ANCHORED_WIDTH)?!=sb||read_bounded(&mut a,CUSTODY_CHAIN_LIMIT*CUSTODY_WIDTH)?!=ab||read_bounded(&mut f,INTENT_LIMIT*INTENT_WIDTH)?!=ib{return Err(bad())}Ok(result)
}


#[derive(Clone,Debug)]
pub struct IntentPin{pub count:u64,pub digest:Hash,pub signature:[u8;64]}
fn intent_anchor_message(t:&ArchiveTrust<'_>,key:&VerifyingKey,count:u64,digest:Hash)->io::Result<Vec<u8>>{
 let r=[t.trust.writer,t.trust.witnesses[0],t.trust.witnesses[1],t.trust.witnesses[2],*t.trust.journal_authority,*t.trust.archive_authority,t.observer,t.authority,t.anchor,t.custodian,*key];
 if r.iter().enumerate().any(|(i,k)|k.is_weak()||r[..i].contains(k)){return Err(bad())}
 let mut m=b"QUARTZ/G213/INTENT-PIN\0".to_vec();m.extend(Sessions::new(t.observer,t.trust)?.context);for k in &r{m.extend(k.as_bytes())}m.extend(count.to_be_bytes());m.extend(digest);Ok(m)
}
pub fn pin_intents(t:&ArchiveTrust<'_>,key:&VerifyingKey,bytes:&[u8],sign:impl FnOnce(&[u8])->[u8;64])->io::Result<IntentPin>{
 let rows=replay_intents(t,bytes)?;let count=rows.len()as u64;let digest=hash(bytes);
 let m=intent_anchor_message(t,key,count,digest)?;let signature=sign(&m);key.verify_strict(&m,&Signature::from_bytes(&signature)).map_err(|_|bad())?;Ok(IntentPin{count,digest,signature})
}
fn verify_intent_pin(t:&ArchiveTrust<'_>,key:&VerifyingKey,pin:&IntentPin,bytes:&[u8],minimum:u64)->io::Result<()>{
 if pin.count<minimum||pin.count>INTENT_LIMIT as u64||bytes.len()!=pin.count as usize*INTENT_WIDTH||hash(bytes)!=pin.digest{return Err(bad())}
 key.verify_strict(&intent_anchor_message(t,key,pin.count,pin.digest)?,&Signature::from_bytes(&pin.signature)).map_err(|_|bad())?;
 replay_intents(t,bytes)?;Ok(())
}
/// Exact anchored intent inventory, with separate publication trust.
pub fn recover_anchored_intents(s:&[u8],a:&[u8],i:&[u8],t:&ArchiveTrust<'_>,key:&VerifyingKey,pin:&IntentPin,minimum:u64,published:Hash,published_minimum:u64)->io::Result<RecoveryClass>{
 verify_intent_pin(t,key,pin,i,minimum)?;
 let rows=replay_intents(t,i)?;
 if let Some(last)=rows.last(){
 if last.count<published_minimum||last.count==published_minimum&&published!=last.next_tip{return Ok(RecoveryClass::Quarantine)}
 classify_transaction(t,last,s,a,published)
 }else{
 let r=t.replay(s,a,published,published_minimum)?;
 if r.local_records!=0||r.acknowledged!=0{return Ok(RecoveryClass::Quarantine)}
 Ok(RecoveryClass::Published)
 }
}
/// An intent must be externally signed before this guarded commit pathway writes.
impl IntentGuard{
 pub fn anchored_commit(self,t:&ArchiveTrust<'_>,key:&VerifyingKey,pin:&IntentPin,minimum:u64)->io::Result<TransactionIntent>{
 verify_intent_pin(t,key,pin,&self.base_i,minimum)?;self.commit()
 }
}


 /// Public guarded transaction. The checkpoint authority is pinned for the lifetime of this capability.
 /// The caller supplies trusted publication and intent checkpoints; no freshness discovery is implied.
 pub struct Sovereign<'a>{trust:ArchiveTrust<'a>,key:VerifyingKey,genesis:Option<Hash>}
 pub struct Pending<'a>{guard:IntentGuard,trust:ArchiveTrust<'a>,key:VerifyingKey}
 impl<'a> Sovereign<'a>{
 fn new(trust:ArchiveTrust<'a>,key:VerifyingKey)->io::Result<Self>{
 intent_anchor_message(&trust,&key,0,[0;32])?;Ok(Self{trust,key,genesis:None})
 }
 pub fn prepare(&self,session:&Path,archive:&Path,intents:&Path,prior:&IntentPin,minimum:u64,published:Hash,published_minimum:u64,sf:[u8;257],af:[u8;200],next:Hash,sign:impl FnOnce(&[u8])->[u8;64])->io::Result<Pending<'a>>{
 let t=&self.trust;
 // Verify the predecessor pin within the same locked preparation operation.
 let guard=IntentGuard::prepare_checked(session,archive,intents,t,published,published_minimum,sf,af,next,sign,None,None,|ib,ab|{
 if let Some(expected)=self.genesis{let rows=decode_custody(ab)?;if custody_digest(&rows[0].receipt)!=expected{return Err(bad())}}
 verify_intent_pin(t,&self.key,prior,ib,minimum)
 })?;
 Ok(Pending{guard,trust:ArchiveTrust{observer:t.observer,authority:t.authority,trust:t.trust,anchor:t.anchor,custodian:t.custodian},key:self.key})
 }
 }
 impl Pending<'_>{
 pub fn checkpoint_message(&self)->io::Result<Vec<u8>>{
 intent_anchor_message(&self.trust,&self.key,self.guard.intent.count,hash(&self.guard.base_i))
 }
 fn commit(self,pin:&IntentPin)->io::Result<TransactionIntent>{
 let minimum=self.guard.intent.count;self.guard.anchored_commit(&self.trust,&self.key,pin,minimum)
 }
 }


#[derive(Clone,Debug)]
pub struct Constitution{pub initial_custody:Hash,pub initial_intent:Hash,pub signature:[u8;64]}
fn constitution_message(t:&ArchiveTrust<'_>,key:&VerifyingKey,root:&VerifyingKey,c:&Constitution)->io::Result<Vec<u8>>{
 let roles=[t.trust.writer,t.trust.witnesses[0],t.trust.witnesses[1],t.trust.witnesses[2],*t.trust.journal_authority,*t.trust.archive_authority,t.observer,t.authority,t.anchor,t.custodian,*key,*root];
 if roles.iter().enumerate().any(|(i,k)|k.is_weak()||roles[..i].contains(k))||t.trust.ledger==[0;32]||t.trust.genesis==[0;32]{return Err(bad())}
 let mut m=b"QUARTZ/G215/CONSTITUTION\0".to_vec();m.extend(Sessions::new(t.observer,t.trust)?.context);for k in &roles{m.extend(k.as_bytes())}
 for n in [ANCHORED_LIMIT,ANCHORED_WIDTH,CUSTODY_CHAIN_LIMIT,CUSTODY_WIDTH,INTENT_LIMIT,INTENT_WIDTH,LIMIT,MAX_FRAME,MAX_RECORDS,WIDTH]{m.extend((n as u64).to_be_bytes());}
 m.extend(c.initial_custody);m.extend(c.initial_intent);Ok(m)
}
pub fn constitution_digest(t:&ArchiveTrust<'_>,key:&VerifyingKey,root:&VerifyingKey,c:&Constitution)->io::Result<Hash>{
 let mut m=constitution_message(t,key,root,c)?;root.verify_strict(&m,&Signature::from_bytes(&c.signature)).map_err(|_|bad())?;m.extend(c.signature);Ok(hash(&m))
}
pub fn sign_constitution(t:&ArchiveTrust<'_>,key:&VerifyingKey,root:&VerifyingKey,genesis:&CustodyEntry,initial:&IntentPin,sign:impl FnOnce(&[u8])->[u8;64])->io::Result<Constitution>{
 let tip=custody_digest(&genesis.receipt);let a=encode_custody(genesis)?;let r=t.replay(&[],&a,tip,0)?;
 if r.acknowledged!=0{return Err(bad())}verify_intent_pin(t,key,initial,&[],0)?;
 let mut c=Constitution{initial_custody:tip,initial_intent:initial.digest,signature:[0;64]};c.signature=sign(&constitution_message(t,key,root,&c)?);constitution_digest(t,key,root,&c)?;Ok(c)
}
impl<'a> Sovereign<'a>{
 pub fn from_constitution(trust:ArchiveTrust<'a>,key:VerifyingKey,root:VerifyingKey,c:&Constitution,expected:Hash)->io::Result<Self>{
 if constitution_digest(&trust,&key,&root,c)?!=expected||c.initial_intent!=hash(&[]){return Err(bad())}
 Ok(Self{trust,key,genesis:Some(c.initial_custody)})
 }
}


const ENVELOPE_MAGIC:&[u8;8]=b"QZCONST\0";
const ENVELOPE_VERSION:u16=1;
// Domain (25 bytes), context (32), twelve public keys (384),
// ten u64 resource parameters (80), two commitments (64), signature (64).
const CONSTITUTION_DOMAIN:&[u8]=b"QUARTZ/G215/CONSTITUTION\0";
const MESSAGE_WIDTH:usize=CONSTITUTION_DOMAIN.len()+32+12*32+10*8+2*32;
pub const ENVELOPE_WIDTH:usize=8+2+MESSAGE_WIDTH+64;
pub fn encode_constitution(t:&ArchiveTrust<'_>,key:&VerifyingKey,root:&VerifyingKey,c:&Constitution,expected:Hash)->io::Result<Vec<u8>>{
 if constitution_digest(t,key,root,c)?!=expected||c.initial_intent!=hash(&[]){return Err(bad())}
 let m=constitution_message(t,key,root,c)?;
 if m.len()!=MESSAGE_WIDTH{return Err(bad())}
 let mut bytes=Vec::with_capacity(ENVELOPE_WIDTH);
 bytes.extend(ENVELOPE_MAGIC);bytes.extend(ENVELOPE_VERSION.to_be_bytes());bytes.extend(m);bytes.extend(c.signature);
 Ok(bytes)
}
pub fn decode_constitution(bytes:&[u8],t:&ArchiveTrust<'_>,key:&VerifyingKey,root:&VerifyingKey,expected:Hash)->io::Result<Constitution>{
 if bytes.len()!=ENVELOPE_WIDTH||&bytes[..8]!=ENVELOPE_MAGIC||bytes[8..10]!=ENVELOPE_VERSION.to_be_bytes(){return Err(bad())}
 let end=10+MESSAGE_WIDTH;
 let c=Constitution{initial_custody:bytes[end-64..end-32].try_into().map_err(|_|bad())?,initial_intent:bytes[end-32..end].try_into().map_err(|_|bad())?,signature:bytes[end..].try_into().map_err(|_|bad())?};
 // Reconstruct and compare every canonical byte, not just the extracted fields.
 let canonical=encode_constitution(t,key,root,&c,expected)?;
 if canonical.as_slice()!=bytes{return Err(bad())}
 Ok(c)
}
/// Read-only bounded acquisition with cooperative locking and exact readback.
impl<'a> Sovereign<'a>{
 pub fn reopen_constitution(path:&Path,trust:ArchiveTrust<'a>,key:VerifyingKey,root:VerifyingKey,expected:Hash)->io::Result<Self>{
 let mut f=File::open(path)?;f.try_lock_shared().map_err(|_|bad())?;
 let mut bytes=Vec::with_capacity(ENVELOPE_WIDTH+1);
 (&mut f).take((ENVELOPE_WIDTH+1) as u64).read_to_end(&mut bytes)?;
 let c=decode_constitution(&bytes,&trust,&key,&root,expected)?;
 f.seek(SeekFrom::Start(0))?;
 let mut readback=Vec::with_capacity(ENVELOPE_WIDTH+1);
 (&mut f).take((ENVELOPE_WIDTH+1) as u64).read_to_end(&mut readback)?;
 if readback!=bytes{return Err(bad())}
 Self::from_constitution(trust,key,root,&c,expected)
 }
}


#[derive(Debug,PartialEq,Eq)]
pub enum ProvisionState{Absent,Incomplete,GenesisReady,Occupied,Quarantine}
const GENESIS_FILES:[&str;4]=["constitution.bin","sessions.bin","custody.bin","intents.bin"];
fn create_once(path:&Path,bytes:&[u8])->io::Result<()>{
 let mut f=OpenOptions::new().read(true).write(true).create_new(true).open(path)?;
 f.try_lock().map_err(|_|bad())?;
 f.write_all(bytes)?;f.sync_all()?;
 f.seek(SeekFrom::Start(0))?;
 let mut readback=Vec::new();(&mut f).take((bytes.len()+1)as u64).read_to_end(&mut readback)?;
 if readback!=bytes{return Err(bad())}Ok(())
}
/// Caller selects a fresh directory in a trusted parent. Never resumes or deletes incomplete state.
pub fn provision_genesis(dir:&Path,t:&ArchiveTrust<'_>,key:&VerifyingKey,root:&VerifyingKey,c:&Constitution,expected:Hash,genesis:&CustodyEntry,initial:&IntentPin)->io::Result<()>{
 provision_inner(dir,t,key,root,c,expected,genesis,initial,|_|Ok(()))
}
fn provision_inner(dir:&Path,t:&ArchiveTrust<'_>,key:&VerifyingKey,root:&VerifyingKey,c:&Constitution,expected:Hash,genesis:&CustodyEntry,initial:&IntentPin,interrupt:impl Fn(usize)->io::Result<()>)->io::Result<()>{
 let envelope=encode_constitution(t,key,root,c,expected)?;
 let frame=encode_custody(genesis)?;
 if custody_digest(&genesis.receipt)!=c.initial_custody{return Err(bad())}
 let r=t.replay(&[],&frame,c.initial_custody,0)?;
 if r.acknowledged!=0{return Err(bad())}
 verify_intent_pin(t,key,initial,&[],0)?;
 let parent=dir.parent().filter(|p|!p.as_os_str().is_empty()).unwrap_or(Path::new("."));
 std::fs::create_dir(dir)?;
 // Linux qualification boundary: synchronize the directory entry before file creation.
 File::open(parent)?.sync_all()?;
 interrupt(0)?;
 for (i,bytes) in [envelope.as_slice(),&[][..],frame.as_slice(),&[][..]].iter().enumerate(){
 create_once(&dir.join(GENESIS_FILES[i]),bytes)?;
 File::open(dir)?.sync_all()?;
 interrupt(i+1)?;
 }
 if inspect_genesis(dir,t,key,root,expected,initial)?!=ProvisionState::GenesisReady{return Err(bad())}
 Ok(())
}
/// Observation only. Unexpected content, links, or malformed evidence fail closed.
pub fn inspect_genesis(dir:&Path,t:&ArchiveTrust<'_>,key:&VerifyingKey,root:&VerifyingKey,expected:Hash,initial:&IntentPin)->io::Result<ProvisionState>{
 match std::fs::symlink_metadata(dir){
 Err(e) if e.kind()==io::ErrorKind::NotFound=>return Ok(ProvisionState::Absent),
 Err(e)=>return Err(e),Ok(m) if !m.is_dir()||m.file_type().is_symlink()=>return Ok(ProvisionState::Quarantine),_=>{}
 }
 let mut n=0;
 for item in std::fs::read_dir(dir)?{
 let item=item?;let name=item.file_name();
 if !GENESIS_FILES.iter().any(|f|name==std::ffi::OsStr::new(f))||!item.file_type()?.is_file(){return Ok(ProvisionState::Quarantine)}
 n+=1;
 }
 if n!=4{return Ok(ProvisionState::Incomplete)}
 let limits=[ENVELOPE_WIDTH,2*ANCHORED_LIMIT*ANCHORED_WIDTH,CUSTODY_CHAIN_LIMIT*CUSTODY_WIDTH,INTENT_LIMIT*INTENT_WIDTH];
 let mut files=Vec::new();
 for name in GENESIS_FILES{let f=File::open(dir.join(name))?;f.try_lock_shared().map_err(|_|bad())?;files.push(f);}
 let mut rows=Vec::new();
 for (f,limit) in files.iter_mut().zip(limits){rows.push(read_bounded(f,limit)?);}
 let c=match decode_constitution(&rows[0],t,key,root,expected){Ok(c)=>c,Err(_)=>return Ok(ProvisionState::Quarantine)};
 verify_intent_pin(t,key,initial,&[],0)?;
 let state=if !rows[1].is_empty()||!rows[3].is_empty()||rows[2].len()!=CUSTODY_WIDTH{ProvisionState::Occupied}
 else if t.replay(&rows[1],&rows[2],c.initial_custody,0).is_ok(){ProvisionState::GenesisReady}else{ProvisionState::Quarantine};
 for (i,(f,limit)) in files.iter_mut().zip(limits).enumerate(){if read_bounded(f,limit)?!=rows[i]{return Ok(ProvisionState::Quarantine)}}
 Ok(state)
}


pub struct Directory<'a>{identity:Identity,dir:std::path::PathBuf,sovereign:Sovereign<'a>,root:VerifyingKey,expected:Hash}
fn directory_paths(dir:&Path)->io::Result<[std::path::PathBuf;4]>{
 if !std::fs::symlink_metadata(dir)?.is_dir(){return Err(bad())}
 let mut count=0;
 for item in std::fs::read_dir(dir)?{let item=item?;if !item.file_type()?.is_file()||!GENESIS_FILES.iter().any(|n|item.file_name()==std::ffi::OsStr::new(n)){return Err(bad())}count+=1;}
 if count!=4{return Err(bad())}Ok(GENESIS_FILES.map(|n|dir.join(n)))
}
impl<'a> Directory<'a>{
 pub fn open(dir:&Path,trust:ArchiveTrust<'a>,key:VerifyingKey,root:VerifyingKey,expected:Hash,pin:&IntentPin,minimum:u64,published:Hash,published_minimum:u64)->io::Result<Self>{
 directory_paths(dir)?;let dir=std::fs::canonicalize(dir)?;
 let paths=directory_paths(&dir)?;
 let sovereign=Sovereign::reopen_constitution(&paths[0],trust,key,root,expected)?;
 let identity=Identity::capture(&dir)?;let d=Self{identity,dir,sovereign,root,expected};
 if d.inspect(pin,minimum,published,published_minimum)?!=RecoveryClass::Published{return Err(bad())}Ok(d)
 }
 pub fn inspect(&self,pin:&IntentPin,minimum:u64,published:Hash,published_minimum:u64)->io::Result<RecoveryClass>{
 self.identity.validate()?;let paths=directory_paths(&self.dir)?;
 let limits=[ENVELOPE_WIDTH,2*ANCHORED_LIMIT*ANCHORED_WIDTH,CUSTODY_CHAIN_LIMIT*CUSTODY_WIDTH,INTENT_LIMIT*INTENT_WIDTH];
 let mut files=Vec::new();for name in GENESIS_FILES{let f=open_child(&self.identity.held[0],name,false)?;f.try_lock_shared().map_err(|_|bad())?;files.push(f)}
 for (n,f) in files.iter().enumerate(){if !Identity::same(&f.metadata()?,&self.identity.held[n+1].metadata()?){return Err(bad())}}
 let mut bytes=Vec::new();for (f,limit) in files.iter_mut().zip(limits){bytes.push(read_bounded(f,limit)?)}
 let t=&self.sovereign.trust;let key=&self.sovereign.key;
 let c=decode_constitution(&bytes[0],t,key,&self.root,self.expected)?;
 let entries=decode_custody(&bytes[2])?;
 if custody_digest(&entries[0].receipt)!=c.initial_custody{return Err(bad())}
 let class=recover_anchored_intents(&bytes[1],&bytes[2],&bytes[3],t,key,pin,minimum,published,published_minimum)?;
 for (i,(f,limit)) in files.iter_mut().zip(limits).enumerate(){if read_bounded(f,limit)?!=bytes[i]{return Err(bad())}}
 self.identity.validate()?;Ok(class)
 }
 pub fn prepare(&self,prior:&IntentPin,minimum:u64,published:Hash,published_minimum:u64,sf:[u8;257],af:[u8;200],next:Hash,sign:impl FnOnce(&[u8])->[u8;64])->io::Result<Pending<'a>>{
 if self.inspect(prior,minimum,published,published_minimum)?!=RecoveryClass::Published{return Err(bad())}
 let paths=directory_paths(&self.dir)?;
 // The underlying guard rechecks predecessor and genesis under its three mutation locks.
 let t=&self.sovereign.trust;let key=self.sovereign.key;
 let guard=IntentGuard::prepare_checked(&paths[1],&paths[2],&paths[3],t,published,published_minimum,sf,af,next,sign,Some(self.identity.clone_held()?),None,|ib,ab|{
 let rows=decode_custody(ab)?;
 if Some(custody_digest(&rows[0].receipt))!=self.sovereign.genesis{return Err(bad())}
 verify_intent_pin(t,&key,prior,ib,minimum)
 })?;
 Ok(Pending{guard,trust:ArchiveTrust{observer:t.observer,authority:t.authority,trust:t.trust,anchor:t.anchor,custodian:t.custodian},key})
 }
}


#[cfg(unix)]
struct Identity{dir:std::path::PathBuf,held:Vec<File>}
#[cfg(unix)]
impl Identity{
 fn same(a:&std::fs::Metadata,b:&std::fs::Metadata)->bool{
 use std::os::unix::fs::MetadataExt;
 a.dev()==b.dev()&&a.ino()==b.ino()
 }
 fn capture(dir:&Path)->io::Result<Self>{
 directory_paths(dir)?;
 let mut held=vec![File::open(dir)?];
 for name in GENESIS_FILES{let f=open_child(&held[0],name,false)?;held.push(f);}
 let id=Self{dir:dir.to_path_buf(),held};id.validate()?;Ok(id)
 }
 fn validate(&self)->io::Result<()>{
 use std::os::unix::fs::MetadataExt;
 let paths=directory_paths(&self.dir)?;
 let dm=std::fs::symlink_metadata(&self.dir)?;
 if !dm.is_dir()||!Self::same(&dm,&self.held[0].metadata()?){return Err(bad())}
 for (i,p) in paths.iter().enumerate(){
 let m=std::fs::symlink_metadata(p)?;let h=self.held[i+1].metadata()?;
 if !m.is_file()||m.nlink()!=1||h.nlink()!=1||!Self::same(&m,&h){return Err(bad())}
 }
 Ok(())
 }
 fn clone_held(&self)->io::Result<Self>{Ok(Self{dir:self.dir.clone(),held:self.held.iter().map(File::try_clone).collect::<io::Result<Vec<_>>>()?})}
 fn match_writers(&self,s:&File,a:&File,i:&File)->io::Result<()>{
 self.validate()?;
 for (n,f) in [s,a,i].iter().enumerate(){if !Self::same(&f.metadata()?,&self.held[n+2].metadata()?){return Err(bad())}}
 Ok(())
 }
}


fn open_child(dir:&File,name:&str,write:bool)->io::Result<File>{
 use rustix::fs::{openat,OFlags,Mode};
 use std::os::unix::fs::MetadataExt;
 if !GENESIS_FILES.contains(&name){return Err(bad())}
 let flags=OFlags::CLOEXEC|OFlags::NOFOLLOW|OFlags::NONBLOCK|if write{OFlags::RDWR|OFlags::APPEND}else{OFlags::RDONLY};
 let fd=openat(dir,name,flags,Mode::empty()).map_err(|e|io::Error::from_raw_os_error(e.raw_os_error()))?;
 let f=File::from(fd);let m=f.metadata()?;if !m.is_file()||m.nlink()!=1{return Err(bad())}Ok(f)
}


#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum WriteDisposition{LocalComplete,RetainedQuarantine,DetachedQuarantine,UnreadableQuarantine}
#[derive(Clone,Debug)]
pub struct ObjectReceipt{
 pub intent:TransactionIntent,pub objects:[(u64,u64);5],pub observed:[Option<Hash>;3],
 pub disposition:WriteDisposition,pub sync_completed:bool,pub sync_bits:u8,
}
impl Pending<'_>{
 /// Consumes the pending capability. Receipt is local observation, not signed publication.
 fn reconcile_commit(self,pin:&IntentPin)->io::Result<ObjectReceipt>{
 self.reconcile_inner(pin,|_|Ok(()))
 }
 fn reconcile_inner(self,pin:&IntentPin,interrupt:impl Fn(u8)->io::Result<()>)->io::Result<ObjectReceipt>{
 use std::os::unix::fs::MetadataExt;
 let mut g=self.guard;
 verify_intent_pin(&self.trust,&self.key,pin,&g.base_i,g.intent.count)?;
 let id=g.identity.as_ref().ok_or_else(bad)?;
 let mut objects=[(0,0);5];
 for (i,f) in id.held.iter().enumerate(){let m=f.metadata()?;objects[i]=(m.dev(),m.ino());}
 let intent=g.intent.clone();
 let mut expected_s=g.base_s.clone();expected_s.extend(g.session_frame);
 let mut expected_a=g.base_a.clone();expected_a.extend(g.archive_frame);
 let expected_i=g.base_i.clone();
 // Clone the already locked writer descriptors: retain exact objects even if commit fails.
 let mut s=g.session.try_clone()?;let mut a=g.archive.try_clone()?;let mut i=g.intents.try_clone()?;
 let retained=id.clone_held()?;
 let mut evidence=g.receipt_lease.as_ref().map(|l|->io::Result<ReceiptLease>{Ok(ReceiptLease{path:l.path.clone(),file:l.file.try_clone()?,baseline:l.baseline.clone(),constitution:l.constitution})}).transpose()?;
 let mut synced=false;let milestones=std::cell::Cell::new(0u8);
 let result=g.commit_inner(|stage|{
 if stage==2{milestones.set(milestones.get()|1)}if stage==4{milestones.set(milestones.get()|2)}
 interrupt(stage)?;
 Ok(())
 });
 // Successful return implies both writer sync calls and final readback completed.
 if result.is_ok(){synced=true;}
 let sb=read_bounded(&mut s,2*ANCHORED_LIMIT*ANCHORED_WIDTH).ok();
 let ab=read_bounded(&mut a,CUSTODY_CHAIN_LIMIT*CUSTODY_WIDTH).ok();
 let ib=read_bounded(&mut i,INTENT_LIMIT*INTENT_WIDTH).ok();
 let observed=[sb.as_ref().map(|v|hash(v)),ab.as_ref().map(|v|hash(v)),ib.as_ref().map(|v|hash(v))];
 let attached=retained.match_writers(&s,&a,&i).is_ok();
 let evidence_ok=evidence.as_mut().map(|l|l.validate().is_ok()).unwrap_or(true);
 let disposition=if observed.iter().any(Option::is_none){WriteDisposition::UnreadableQuarantine}
 else if !attached{WriteDisposition::DetachedQuarantine}
 else if evidence_ok&&synced&&sb.as_ref()==Some(&expected_s)&&ab.as_ref()==Some(&expected_a)&&ib.as_ref()==Some(&expected_i){WriteDisposition::LocalComplete}
 else{WriteDisposition::RetainedQuarantine};
 Ok(ObjectReceipt{intent,objects,observed,disposition,sync_completed:synced,sync_bits:milestones.get()})
 }
}


pub const RECEIPT_WIDTH:usize=614;
pub const RECEIPT_LIMIT:usize=INTENT_LIMIT;
/// Signed frame: magic/version, constitution, predecessor, signed intent, object
/// identities, three tagged digests, disposition, sync bits, completion bit, signature.
fn receipt_frame(t:&ArchiveTrust<'_>,constitution:Hash,previous:Hash,r:&ObjectReceipt)->io::Result<Vec<u8>>{
 t.authority.verify_strict(&intent_message(t,&r.intent)?,&Signature::from_bytes(&r.intent.signature)).map_err(|_|bad())?;
 if r.intent.count==0||r.intent.count>INTENT_LIMIT as u64||constitution==[0;32]||r.sync_bits>3||r.sync_bits==2||r.sync_completed&&r.sync_bits!=3{return Err(bad())}
 if r.disposition==WriteDisposition::LocalComplete&&(!r.sync_completed||r.observed[0]!=Some(r.intent.after_session)||r.observed[1]!=Some(r.intent.after_archive)||r.observed[2].is_none()){return Err(bad())}
 let mut v=b"QZREC\0\x01\0".to_vec();v.extend(constitution);v.extend(previous);v.extend(encode_intent(&r.intent));
 for (d,i) in r.objects{v.extend(d.to_be_bytes());v.extend(i.to_be_bytes());}
 for h in r.observed{v.push(u8::from(h.is_some()));v.extend(h.unwrap_or([0;32]));}
 v.push(match r.disposition{WriteDisposition::LocalComplete=>0,WriteDisposition::RetainedQuarantine=>1,WriteDisposition::DetachedQuarantine=>2,WriteDisposition::UnreadableQuarantine=>3});
 v.push(r.sync_bits);v.push(u8::from(r.sync_completed));Ok(v)
}
fn receipt_message(t:&ArchiveTrust<'_>,frame:&[u8])->io::Result<Vec<u8>>{
 let mut m=b"QUARTZ/G223/RECONCILIATION\0".to_vec();m.extend(Sessions::new(t.observer,t.trust)?.context);m.extend(t.observer.as_bytes());m.extend(frame);Ok(m)
}
fn verify_receipt(t:&ArchiveTrust<'_>,constitution:Hash,previous:Hash,frame:&[u8])->io::Result<u64>{
 if frame.len()!=RECEIPT_WIDTH||&frame[..8]!=b"QZREC\0\x01\0"||frame[8..40]!=constitution||frame[40..72]!=previous{return Err(bad())}
 let intent=decode_intent(&frame[72..368])?;
 let mut objects=[(0,0);5];for (n,p) in frame[368..448].chunks_exact(16).enumerate(){objects[n]=(u64::from_be_bytes(p[..8].try_into().unwrap()),u64::from_be_bytes(p[8..].try_into().unwrap()));}
 let mut observed=[None;3];for (n,p) in frame[448..547].chunks_exact(33).enumerate(){match p[0]{0 if p[1..].iter().all(|b|*b==0)=>{},1=>observed[n]=Some(p[1..].try_into().unwrap()),_=>return Err(bad())}}
 let disposition=match frame[547]{0=>WriteDisposition::LocalComplete,1=>WriteDisposition::RetainedQuarantine,2=>WriteDisposition::DetachedQuarantine,3=>WriteDisposition::UnreadableQuarantine,_=>return Err(bad())};
 let sync_completed=match frame[549]{0=>false,1=>true,_=>return Err(bad())};
 let r=ObjectReceipt{intent,objects,observed,disposition,sync_bits:frame[548],sync_completed};
 if receipt_frame(t,constitution,previous,&r)?.as_slice()!=&frame[..550]{return Err(bad())}
 t.observer.verify_strict(&receipt_message(t,&frame[..550])?,&Signature::from_bytes(&frame[550..].try_into().unwrap())).map_err(|_|bad())?;
 Ok(r.intent.count)
}
#[derive(Debug,PartialEq,Eq)]
pub struct ReceiptHead{pub count:u64,pub tip:Hash}
fn replay_receipts(t:&ArchiveTrust<'_>,constitution:Hash,bytes:&[u8])->io::Result<ReceiptHead>{
 if bytes.len()>RECEIPT_WIDTH*RECEIPT_LIMIT||bytes.len()%RECEIPT_WIDTH!=0{return Err(bad())}
 let mut head=ReceiptHead{count:0,tip:[0;32]};
 for frame in bytes.chunks_exact(RECEIPT_WIDTH){let n=verify_receipt(t,constitution,head.tip,frame)?;if n!=head.count+1{return Err(bad())}head.count=n;head.tip=hash(frame);}
 Ok(head)
}
pub fn inspect_receipts(path:&Path,t:&ArchiveTrust<'_>,constitution:Hash,expected:&ReceiptHead)->io::Result<ReceiptHead>{
 let mut f=File::open(path)?;f.try_lock_shared().map_err(|_|bad())?;
 let b=read_bounded(&mut f,RECEIPT_WIDTH*RECEIPT_LIMIT)?;
 let h=replay_receipts(t,constitution,&b)?;if &h!=expected||read_bounded(&mut f,RECEIPT_WIDTH*RECEIPT_LIMIT)?!=b{return Err(bad())}Ok(h)
}
/// Precreated separate evidence file, trusted parent, cooperating writer lock.
pub fn retain_receipt(path:&Path,t:&ArchiveTrust<'_>,constitution:Hash,expected:&ReceiptHead,r:&ObjectReceipt,sign:impl FnOnce(&[u8])->[u8;64])->io::Result<ReceiptHead>{
 let mut f=OpenOptions::new().read(true).append(true).open(path)?;f.try_lock().map_err(|_|bad())?;
 let mut b=read_bounded(&mut f,RECEIPT_WIDTH*RECEIPT_LIMIT)?;
 let head=replay_receipts(t,constitution,&b)?;
 if &head!=expected||head.count>=RECEIPT_LIMIT as u64||r.intent.count!=head.count+1{return Err(bad())}
 let mut frame=receipt_frame(t,constitution,head.tip,r)?;
 let sig=sign(&receipt_message(t,&frame)?);frame.extend(sig);
 verify_receipt(t,constitution,head.tip,&frame)?;
 if read_bounded(&mut f,RECEIPT_WIDTH*RECEIPT_LIMIT)?!=b{return Err(bad())}
 f.write_all(&frame)?;f.sync_all()?;b.extend(&frame);
 if read_bounded(&mut f,RECEIPT_WIDTH*RECEIPT_LIMIT)?!=b{return Err(bad())}
 Ok(ReceiptHead{count:r.intent.count,tip:hash(&frame)})
}


fn receipt_admission(t:&ArchiveTrust<'_>,constitution:Hash,receipts:&[u8],intents:&[u8],expected:&ReceiptHead)->io::Result<()>{
 let h=replay_receipts(t,constitution,receipts)?;
 let rows=replay_intents(t,intents)?;
 if &h!=expected||h.count!=rows.len()as u64{return Err(bad())}
 let mut prefix=Sha256::new();
 for (r,i) in receipts.chunks_exact(RECEIPT_WIDTH).zip(intents.chunks_exact(INTENT_WIDTH)){
 prefix.update(i);
 let digest:Hash=prefix.clone().finalize().into();
 if &r[72..368]!=i||r[547]!=0||r[548]!=3||r[549]!=1||r[514]!=1||r[515..547]!=digest{return Err(bad())}
 }
 Ok(())
}
/// Mandatory receipt admission. Receipt storage is separate from the four-file directory.
/// The caller must supply an externally trusted current receipt head.
pub struct ReconciledDirectory<'a>{inner:Directory<'a>,receipt_path:std::path::PathBuf,receipt_file:File}
impl<'a> ReconciledDirectory<'a>{
 pub fn open(dir:&Path,receipt_path:&Path,trust:ArchiveTrust<'a>,key:VerifyingKey,root:VerifyingKey,expected:Hash,pin:&IntentPin,minimum:u64,published:Hash,published_minimum:u64,head:&ReceiptHead)->io::Result<Self>{
 use std::os::unix::fs::MetadataExt;
 let m=std::fs::symlink_metadata(receipt_path)?;
 if !m.is_file()||m.nlink()!=1{return Err(bad())}
 let receipt_file=File::open(receipt_path)?;
 if !Identity::same(&m,&receipt_file.metadata()?){return Err(bad())}
 let receipt_path=std::fs::canonicalize(receipt_path)?;
 let inner=Directory::open(dir,trust,key,root,expected,pin,minimum,published,published_minimum)?;
 let this=Self{inner,receipt_path,receipt_file};
 let mut f=this.lock_receipts()?;let bytes=read_bounded(&mut f,RECEIPT_WIDTH*RECEIPT_LIMIT)?;
 let mut i=open_child(&this.inner.identity.held[0],GENESIS_FILES[3],false)?;i.try_lock_shared().map_err(|_|bad())?;
 let ib=read_bounded(&mut i,INTENT_LIMIT*INTENT_WIDTH)?;
 verify_intent_pin(&this.inner.sovereign.trust,&key,pin,&ib,minimum)?;
 if pin.count!=published_minimum{return Err(bad())}
 receipt_admission(&this.inner.sovereign.trust,expected,&bytes,&ib,head)?;
 this.validate_receipt(&f)?;Ok(this)
 }
 fn validate_receipt(&self,f:&File)->io::Result<()>{
 use std::os::unix::fs::MetadataExt;
 let m=std::fs::symlink_metadata(&self.receipt_path)?;let held=self.receipt_file.metadata()?;
 if !m.is_file()||m.nlink()!=1||held.nlink()!=1||!Identity::same(&m,&held)||!Identity::same(&f.metadata()?,&held){return Err(bad())}
 for other in &self.inner.identity.held{if Identity::same(&held,&other.metadata()?){return Err(bad())}}
 Ok(())
 }
 fn lock_receipts(&self)->io::Result<File>{
 let f=File::open(&self.receipt_path)?;f.try_lock_shared().map_err(|_|bad())?;self.validate_receipt(&f)?;Ok(f)
 }
 pub fn prepare(&self,prior:&IntentPin,minimum:u64,published:Hash,published_minimum:u64,head:&ReceiptHead,sf:[u8;257],af:[u8;200],next:Hash,sign:impl FnOnce(&[u8])->[u8;64])->io::Result<Pending<'a>>{
 if prior.count!=published_minimum||self.inner.inspect(prior,minimum,published,published_minimum)?!=RecoveryClass::Published{return Err(bad())}
 let mut rf=OpenOptions::new().read(true).append(true).open(&self.receipt_path)?;rf.try_lock().map_err(|_|bad())?;self.validate_receipt(&rf)?;let rb=read_bounded(&mut rf,RECEIPT_WIDTH*RECEIPT_LIMIT)?;
 let paths=directory_paths(&self.inner.dir)?;
 let t=&self.inner.sovereign.trust;let key=self.inner.sovereign.key;
 let lease=ReceiptLease{path:self.receipt_path.clone(),file:rf,baseline:rb.clone(),constitution:self.inner.expected};
 let guard=IntentGuard::prepare_checked(&paths[1],&paths[2],&paths[3],t,published,published_minimum,sf,af,next,sign,Some(self.inner.identity.clone_held()?),Some(lease),|ib,ab|{
 let rows=decode_custody(ab)?;
 if Some(custody_digest(&rows[0].receipt))!=self.inner.sovereign.genesis{return Err(bad())}
 verify_intent_pin(t,&key,prior,ib,minimum)?;
 receipt_admission(t,self.inner.expected,&rb,ib,head)?;
 Ok(())
 })?;
 Ok(Pending{guard,trust:ArchiveTrust{observer:t.observer,authority:t.authority,trust:t.trust,anchor:t.anchor,custodian:t.custodian},key})
 }
}


struct ReceiptLease{path:std::path::PathBuf,file:File,baseline:Vec<u8>,constitution:Hash}
impl ReceiptLease{
 fn validate(&mut self)->io::Result<()>{
 use std::os::unix::fs::MetadataExt;
 let m=std::fs::symlink_metadata(&self.path)?;let held=self.file.metadata()?;
 if !m.is_file()||m.nlink()!=1||held.nlink()!=1||!Identity::same(&m,&held){return Err(bad())}
 if read_bounded(&mut self.file,RECEIPT_WIDTH*RECEIPT_LIMIT)?!=self.baseline{return Err(bad())}Ok(())
 }
}


#[derive(Debug)]
pub enum RetentionOutcome{
 Retained{receipt:ObjectReceipt,head:ReceiptHead},
 Unretained{receipt:ObjectReceipt},
}
impl Pending<'_>{
 /// Keep all writer locks and exclusive receipt ownership until retention completes.
 /// Unretained evidence is not reconciled completion and cannot authorize succession.
 pub fn commit_and_retain(self,pin:&IntentPin,sign:impl FnOnce(&[u8])->[u8;64])->io::Result<RetentionOutcome>{self.commit_retain_inner(pin,sign,|_|Ok(()))}
 fn commit_retain_inner(self,pin:&IntentPin,sign:impl FnOnce(&[u8])->[u8;64],interrupt:impl Fn(u8)->io::Result<()>)->io::Result<RetentionOutcome>{
 let t=ArchiveTrust{observer:self.trust.observer,authority:self.trust.authority,trust:self.trust.trust,anchor:self.trust.anchor,custodian:self.trust.custodian};
 let l=self.guard.receipt_lease.as_ref().ok_or_else(bad)?;
 let mut lease=ReceiptLease{path:l.path.clone(),file:l.file.try_clone()?,baseline:l.baseline.clone(),constitution:l.constitution};
 let held=[self.guard.session.try_clone()?,self.guard.archive.try_clone()?,self.guard.intents.try_clone()?];
 let identity=self.guard.identity.as_ref().ok_or_else(bad)?.clone_held()?;
 let receipt=self.reconcile_inner(pin,|stage|interrupt(stage))?;
 let retained=(||->io::Result<ReceiptHead>{
 lease.validate()?;
 let head=replay_receipts(&t,lease.constitution,&lease.baseline)?;
 if head.count>=RECEIPT_LIMIT as u64||receipt.intent.count!=head.count+1{return Err(bad())}
 let mut frame=receipt_frame(&t,lease.constitution,head.tip,&receipt)?;
 frame.extend(sign(&receipt_message(&t,&frame)?));
 verify_receipt(&t,lease.constitution,head.tip,&frame)?;
 lease.validate()?;
 // Recheck observed writer bytes after the observer callback, not just before it.
 for (n,(f,limit)) in held.iter().zip([2*ANCHORED_LIMIT*ANCHORED_WIDTH,CUSTODY_CHAIN_LIMIT*CUSTODY_WIDTH,INTENT_LIMIT*INTENT_WIDTH]).enumerate(){
 let mut f=f.try_clone()?;if read_bounded(&mut f,limit).ok().map(|b|hash(&b))!=receipt.observed[n]{return Err(bad())}
 }
 if receipt.disposition==WriteDisposition::LocalComplete{identity.match_writers(&held[0],&held[1],&held[2])?;}
 lease.file.write_all(&frame)?;interrupt(5)?;lease.file.sync_all()?;interrupt(6)?;lease.baseline.extend(&frame);lease.validate()?;interrupt(7)?;
 if receipt.disposition==WriteDisposition::LocalComplete{identity.match_writers(&held[0],&held[1],&held[2])?;}
 Ok(ReceiptHead{count:receipt.intent.count,tip:hash(&frame)})
 })();
 match retained{Ok(head)=>Ok(RetentionOutcome::Retained{receipt,head}),Err(_)=>Ok(RetentionOutcome::Unretained{receipt})}
 }
}


#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum RestartDisposition{Authenticated,MissingReceipt,PartialReceipt,UnacknowledgedReceipt,Quarantined,Inconsistent}
#[derive(Debug)]
pub struct RestartReport{pub disposition:RestartDisposition,pub intent_count:u64,pub complete_frames:usize,pub trailing_bytes:usize,pub receipt_digest:Hash}
fn classify_receipt_restart(t:&ArchiveTrust<'_>,constitution:Hash,rb:&[u8],ib:&[u8],expected:&ReceiptHead,class:RecoveryClass)->io::Result<RestartReport>{
 let rows=replay_intents(t,ib)?;
 let n=rb.len()/RECEIPT_WIDTH;let tail=rb.len()%RECEIPT_WIDTH;
 let mut report=RestartReport{disposition:RestartDisposition::Inconsistent,intent_count:rows.len()as u64,complete_frames:n,trailing_bytes:tail,receipt_digest:hash(rb)};
 if rb.len()>RECEIPT_WIDTH*RECEIPT_LIMIT||n>rows.len(){return Ok(report)}
 let mut head=ReceiptHead{count:0,tip:[0;32]};let mut prefix=Sha256::new();let mut quarantine=false;
 let mut pinned=expected.count==0&&expected.tip==[0;32];
 for (r,i) in rb[..n*RECEIPT_WIDTH].chunks_exact(RECEIPT_WIDTH).zip(ib.chunks_exact(INTENT_WIDTH)){
 let count=match verify_receipt(t,constitution,head.tip,r){Ok(c)=>c,Err(_)=>return Ok(report)};
 if count!=head.count+1||&r[72..368]!=i{return Ok(report)}
 prefix.update(i);let digest:Hash=prefix.clone().finalize().into();
 if r[547]==0{if r[548]!=3||r[549]!=1||r[514]!=1||r[515..547]!=digest{return Ok(report)}}else{quarantine=true}
 head=ReceiptHead{count,tip:hash(r)};
 if head.count==expected.count&&head.tip==expected.tip{pinned=true}
 }
 if !pinned{return Ok(report)}
 report.disposition=if quarantine||class==RecoveryClass::Quarantine{RestartDisposition::Quarantined}
 else if tail!=0{if n<rows.len(){RestartDisposition::PartialReceipt}else{RestartDisposition::Inconsistent}}
 else if n<rows.len(){RestartDisposition::MissingReceipt}
 else if head!=*expected||class!=RecoveryClass::Published{RestartDisposition::UnacknowledgedReceipt}
 else{RestartDisposition::Authenticated};
 Ok(report)
}
/// Read-only snapshot under cooperative shared locks. No recovery authority is returned.
pub fn inspect_restart(dir:&Path,receipt_path:&Path,t:&ArchiveTrust<'_>,key:&VerifyingKey,root:&VerifyingKey,constitution:Hash,pin:&IntentPin,minimum:u64,published:Hash,published_minimum:u64,expected:&ReceiptHead)->io::Result<RestartReport>{
 use std::os::unix::fs::MetadataExt;
 let dir=std::fs::canonicalize(dir)?;let id=Identity::capture(&dir)?;
 let m=std::fs::symlink_metadata(receipt_path)?;
 if !m.is_file()||m.nlink()!=1{return Err(bad())}
 let mut rf=File::open(receipt_path)?;rf.try_lock_shared().map_err(|_|bad())?;
 if !Identity::same(&m,&rf.metadata()?){return Err(bad())}
 for f in &id.held{if Identity::same(&m,&f.metadata()?){return Err(bad())}}
 let mut files=Vec::new();
 for (n,name) in GENESIS_FILES.iter().enumerate(){let f=open_child(&id.held[0],name,false)?;f.try_lock_shared().map_err(|_|bad())?;if !Identity::same(&f.metadata()?,&id.held[n+1].metadata()?){return Err(bad())}files.push(f)}
 let limits=[ENVELOPE_WIDTH,2*ANCHORED_LIMIT*ANCHORED_WIDTH,CUSTODY_CHAIN_LIMIT*CUSTODY_WIDTH,INTENT_LIMIT*INTENT_WIDTH];
 let mut bytes=Vec::new();for (f,limit) in files.iter_mut().zip(limits){bytes.push(read_bounded(f,limit)?)}
 let rb=read_bounded(&mut rf,RECEIPT_WIDTH*RECEIPT_LIMIT)?;
 let c=decode_constitution(&bytes[0],t,key,root,constitution)?;
 let entries=decode_custody(&bytes[2])?;
 if custody_digest(&entries.first().ok_or_else(bad)?.receipt)!=c.initial_custody{return Err(bad())}
 let class=recover_anchored_intents(&bytes[1],&bytes[2],&bytes[3],t,key,pin,minimum,published,published_minimum)?;
 let report=classify_receipt_restart(t,constitution,&rb,&bytes[3],expected,class)?;
 for (n,(f,limit)) in files.iter_mut().zip(limits).enumerate(){if read_bounded(f,limit)?!=bytes[n]{return Err(bad())}}
 if read_bounded(&mut rf,RECEIPT_WIDTH*RECEIPT_LIMIT)?!=rb{return Err(bad())}
 let now=std::fs::symlink_metadata(receipt_path)?;
 if !now.is_file()||now.nlink()!=1||!Identity::same(&now,&rf.metadata()?){return Err(bad())}
 id.validate()?;Ok(report)
}


pub const CHECKPOINT_WIDTH:usize=288;
/// Root-signed restart expectation, bound to constitution and both historical heads.
/// Freshness of the exact checkpoint digest must be supplied independently.
pub struct RestartCheckpoint{pub intent:IntentPin,pub published:Hash,pub published_minimum:u64,pub receipt:ReceiptHead}
fn checkpoint_body(constitution:Hash,c:&RestartCheckpoint)->Vec<u8>{
 let mut b=b"QZCP\0\x01\0\0".to_vec();b.extend(constitution);
 b.extend(c.intent.count.to_be_bytes());b.extend(c.intent.digest);b.extend(c.intent.signature);
 b.extend(c.published);b.extend(c.published_minimum.to_be_bytes());b.extend(c.receipt.count.to_be_bytes());b.extend(c.receipt.tip);b
}
fn checkpoint_message(body:&[u8])->Vec<u8>{let mut m=b"QUARTZ/G230/RESTART\0".to_vec();m.extend(body);m}
pub fn sign_restart_checkpoint(t:&ArchiveTrust<'_>,key:&VerifyingKey,root:&VerifyingKey,constitution:Hash,c:&RestartCheckpoint,sign:impl FnOnce(&[u8])->[u8;64])->io::Result<Vec<u8>>{
 let roles=[t.trust.writer,t.trust.witnesses[0],t.trust.witnesses[1],t.trust.witnesses[2],*t.trust.journal_authority,*t.trust.archive_authority,t.observer,t.authority,t.anchor,t.custodian,*key];
 if root.is_weak()||roles.contains(root)||constitution==[0;32]||c.published_minimum>c.intent.count||c.receipt.count>c.intent.count||c.intent.count>INTENT_LIMIT as u64{return Err(bad())}
 key.verify_strict(&intent_anchor_message(t,key,c.intent.count,c.intent.digest)?,&Signature::from_bytes(&c.intent.signature)).map_err(|_|bad())?;
 let mut b=checkpoint_body(constitution,c);let sig=sign(&checkpoint_message(&b));root.verify_strict(&checkpoint_message(&b),&Signature::from_bytes(&sig)).map_err(|_|bad())?;b.extend(sig);Ok(b)
}
pub fn decode_restart_checkpoint(t:&ArchiveTrust<'_>,key:&VerifyingKey,root:&VerifyingKey,constitution:Hash,bytes:&[u8],expected:Hash)->io::Result<RestartCheckpoint>{
 if bytes.len()!=CHECKPOINT_WIDTH||hash(bytes)!=expected||&bytes[..8]!=b"QZCP\0\x01\0\0"||bytes[8..40]!=constitution{return Err(bad())}
 let c=RestartCheckpoint{intent:IntentPin{count:u64::from_be_bytes(bytes[40..48].try_into().unwrap()),digest:bytes[48..80].try_into().unwrap(),signature:bytes[80..144].try_into().unwrap()},published:bytes[144..176].try_into().unwrap(),published_minimum:u64::from_be_bytes(bytes[176..184].try_into().unwrap()),receipt:ReceiptHead{count:u64::from_be_bytes(bytes[184..192].try_into().unwrap()),tip:bytes[192..224].try_into().unwrap()}};
 let sig:[u8;64]=bytes[224..].try_into().map_err(|_|bad())?;
 if sign_restart_checkpoint(t,key,root,constitution,&c,|_|sig)?.as_slice()!=bytes{return Err(bad())}Ok(c)
}
pub fn inspect_checkpoint_restart(dir:&Path,receipt_path:&Path,t:&ArchiveTrust<'_>,key:&VerifyingKey,root:&VerifyingKey,constitution:Hash,checkpoint:&[u8],expected:Hash)->io::Result<RestartReport>{
 let c=decode_restart_checkpoint(t,key,root,constitution,checkpoint,expected)?;
 inspect_restart(dir,receipt_path,t,key,root,constitution,&c.intent,c.intent.count,c.published,c.published_minimum,&c.receipt)
}


pub const ENDORSEMENT_WIDTH:usize=304;
/// All three constitution-authorized witnesses endorse the same epoch and checkpoint.
pub struct EndorsementPin{pub epoch:u64,pub predecessor:Hash,pub checkpoint:Hash}
fn endorsement_body(constitution:Hash,p:&EndorsementPin)->io::Result<Vec<u8>>{
 if constitution==[0;32]||p.epoch==0||p.checkpoint==[0;32]||(p.epoch==1)!=(p.predecessor==[0;32]){return Err(bad())}
 let mut b=b"QZWIT\0\x01\0".to_vec();b.extend(constitution);b.extend(p.epoch.to_be_bytes());b.extend(p.predecessor);b.extend(p.checkpoint);Ok(b)
}
fn endorsement_message(body:&[u8],slot:usize,witnesses:&[VerifyingKey;3])->Vec<u8>{
 let mut m=b"QUARTZ/G233/WITNESS\0".to_vec();m.push(slot as u8);for k in witnesses{m.extend(k.as_bytes());}m.extend(body);m
}
pub fn endorsement_messages(t:&ArchiveTrust<'_>,key:&VerifyingKey,root:&VerifyingKey,constitution:Hash,p:&EndorsementPin,checkpoint:&[u8])->io::Result<[Vec<u8>;3]>{
 decode_restart_checkpoint(t,key,root,constitution,checkpoint,p.checkpoint)?;
 let body=endorsement_body(constitution,p)?;
 Ok(std::array::from_fn(|i|endorsement_message(&body,i,&t.trust.witnesses)))
}
pub fn assemble_endorsement(t:&ArchiveTrust<'_>,key:&VerifyingKey,root:&VerifyingKey,constitution:Hash,p:&EndorsementPin,checkpoint:&[u8],signatures:[[u8;64];3])->io::Result<Vec<u8>>{
 let messages=endorsement_messages(t,key,root,constitution,p,checkpoint)?;
 let mut b=endorsement_body(constitution,p)?;
 for i in 0..3{t.trust.witnesses[i].verify_strict(&messages[i],&Signature::from_bytes(&signatures[i])).map_err(|_|bad())?;b.extend(signatures[i]);}Ok(b)
}
pub fn verify_endorsement(t:&ArchiveTrust<'_>,key:&VerifyingKey,root:&VerifyingKey,constitution:Hash,p:&EndorsementPin,checkpoint:&[u8],bytes:&[u8])->io::Result<Hash>{
 if bytes.len()!=ENDORSEMENT_WIDTH{return Err(bad())}
 let sigs=std::array::from_fn(|i|bytes[112+i*64..176+i*64].try_into().unwrap());
 if assemble_endorsement(t,key,root,constitution,p,checkpoint,sigs)?.as_slice()!=bytes{return Err(bad())}
 Ok(hash(bytes))
}
pub fn inspect_endorsed_restart(dir:&Path,receipt_path:&Path,t:&ArchiveTrust<'_>,key:&VerifyingKey,root:&VerifyingKey,constitution:Hash,p:&EndorsementPin,checkpoint:&[u8],endorsement:&[u8])->io::Result<RestartReport>{
 verify_endorsement(t,key,root,constitution,p,checkpoint,endorsement)?;
 inspect_checkpoint_restart(dir,receipt_path,t,key,root,constitution,checkpoint,p.checkpoint)
}


pub const ENDORSEMENT_RECORD_WIDTH:usize=CHECKPOINT_WIDTH+ENDORSEMENT_WIDTH;
pub const ENDORSEMENT_LIMIT:usize=INTENT_LIMIT;
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct EndorsementHead{pub epoch:u64,pub tip:Hash}
fn replay_endorsements(t:&ArchiveTrust<'_>,key:&VerifyingKey,root:&VerifyingKey,constitution:Hash,bytes:&[u8])->io::Result<EndorsementHead>{
 if bytes.len()>ENDORSEMENT_RECORD_WIDTH*ENDORSEMENT_LIMIT||bytes.len()%ENDORSEMENT_RECORD_WIDTH!=0{return Err(bad())}
 let mut head=EndorsementHead{epoch:0,tip:[0;32]};
 for record in bytes.chunks_exact(ENDORSEMENT_RECORD_WIDTH){
 let cp=&record[..CHECKPOINT_WIDTH];let e=&record[CHECKPOINT_WIDTH..];
 let pin=EndorsementPin{epoch:head.epoch+1,predecessor:head.tip,checkpoint:hash(cp)};
 head.tip=verify_endorsement(t,key,root,constitution,&pin,cp,e)?;head.epoch=pin.epoch;
 }
 Ok(head)
}
pub fn inspect_endorsement_ledger(path:&Path,t:&ArchiveTrust<'_>,key:&VerifyingKey,root:&VerifyingKey,constitution:Hash,expected:&EndorsementHead)->io::Result<EndorsementHead>{
 let mut f=File::open(path)?;f.try_lock_shared().map_err(|_|bad())?;
 let b=read_bounded(&mut f,ENDORSEMENT_RECORD_WIDTH*ENDORSEMENT_LIMIT)?;
 let head=replay_endorsements(t,key,root,constitution,&b)?;
 if &head!=expected||read_bounded(&mut f,ENDORSEMENT_RECORD_WIDTH*ENDORSEMENT_LIMIT)?!=b{return Err(bad())}Ok(head)
}
/// Precreated separate ledger, trusted parent, cooperative exclusive writer lock.
pub fn retain_endorsement(path:&Path,t:&ArchiveTrust<'_>,key:&VerifyingKey,root:&VerifyingKey,constitution:Hash,expected:&EndorsementHead,checkpoint:&[u8],endorsement:&[u8])->io::Result<EndorsementHead>{
 let mut f=OpenOptions::new().read(true).append(true).open(path)?;f.try_lock().map_err(|_|bad())?;
 let mut b=read_bounded(&mut f,ENDORSEMENT_RECORD_WIDTH*ENDORSEMENT_LIMIT)?;
 let head=replay_endorsements(t,key,root,constitution,&b)?;
 if &head!=expected||head.epoch>=ENDORSEMENT_LIMIT as u64{return Err(bad())}
 let p=EndorsementPin{epoch:head.epoch+1,predecessor:head.tip,checkpoint:hash(checkpoint)};
 let tip=verify_endorsement(t,key,root,constitution,&p,checkpoint,endorsement)?;
 if read_bounded(&mut f,ENDORSEMENT_RECORD_WIDTH*ENDORSEMENT_LIMIT)?!=b{return Err(bad())}
 let mut record=Vec::with_capacity(ENDORSEMENT_RECORD_WIDTH);record.extend(checkpoint);record.extend(endorsement);
 f.write_all(&record)?;f.sync_all()?;b.extend(record);
 if read_bounded(&mut f,ENDORSEMENT_RECORD_WIDTH*ENDORSEMENT_LIMIT)?!=b{return Err(bad())}
 Ok(EndorsementHead{epoch:p.epoch,tip})
}


 /// Full evidence snapshot supplied by the caller. This proves prefix continuity,
 /// not that the snapshot is the latest independently published inventory.
 pub struct InheritanceEvidence<'a>{pub constitution:&'a [u8],pub sessions:&'a [u8],pub custody:&'a [u8],pub intents:&'a [u8],pub receipts:&'a [u8]}
 fn monotonic_checkpoint(old:&RestartCheckpoint,new:&RestartCheckpoint)->io::Result<()>{
 if new.intent.count<old.intent.count||new.published_minimum<old.published_minimum||new.receipt.count<old.receipt.count{return Err(bad())}
 if new.intent.count==old.intent.count&&new.intent.digest!=old.intent.digest{return Err(bad())}
 if new.published_minimum==old.published_minimum&&new.published!=old.published{return Err(bad())}
 if new.receipt.count==old.receipt.count&&new.receipt.tip!=old.receipt.tip{return Err(bad())}Ok(())
 }
 /// Index all authenticated prefixes once. Historical checkpoints must match
 /// the same evidence branch, including receipts' canonical intent bytes.
 struct PrefixIndex{intent:Vec<Hash>,publication:Vec<Hash>,receipt:Vec<Hash>}
 fn inheritance_index(t:&ArchiveTrust<'_>,key:&VerifyingKey,root:&VerifyingKey,constitution:Hash,e:&InheritanceEvidence<'_>)->io::Result<PrefixIndex>{
 let c=decode_constitution(e.constitution,t,key,root,constitution)?;
 let rows=replay_intents(t,e.intents)?;
 let entries=decode_custody(e.custody)?;
 if custody_digest(&entries[0].receipt)!=c.initial_custody{return Err(bad())}
 let tip=custody_digest(&entries.last().ok_or_else(bad)?.receipt);
 t.replay(e.sessions,e.custody,tip,(entries.len()-1)as u64)?;
 if entries.len()-1>rows.len()||e.receipts.len()>RECEIPT_WIDTH*RECEIPT_LIMIT||e.receipts.len()%RECEIPT_WIDTH!=0{return Err(bad())}
 let mut intent=vec![hash(&[])];let mut h=Sha256::new();
 for frame in e.intents.chunks_exact(INTENT_WIDTH){h.update(frame);intent.push(h.clone().finalize().into());}
 let publication:Vec<Hash>=entries.iter().map(|x|custody_digest(&x.receipt)).collect();
 for (i,row) in rows.iter().enumerate(){
 if let Some(p)=publication.get(i){if row.prior_tip!=*p{return Err(bad())}}
 if let Some(p)=publication.get(i+1){if row.next_tip!=*p{return Err(bad())}}
 }
 let mut receipt=vec![[0;32]];
 if e.receipts.len()/RECEIPT_WIDTH>rows.len(){return Err(bad())}
 for (i,r) in e.receipts.chunks_exact(RECEIPT_WIDTH).enumerate(){
 if verify_receipt(t,constitution,receipt[i],r)?!=(i+1)as u64||r[72..368]!=e.intents[i*INTENT_WIDTH..(i+1)*INTENT_WIDTH]{return Err(bad())}
 receipt.push(hash(r));
 }
 Ok(PrefixIndex{intent,publication,receipt})
 }
 fn checkpoint_matches(index:&PrefixIndex,c:&RestartCheckpoint)->io::Result<()>{
 if index.intent.get(c.intent.count as usize)!=Some(&c.intent.digest)||index.publication.get(c.published_minimum as usize)!=Some(&c.published)||index.receipt.get(c.receipt.count as usize)!=Some(&c.receipt.tip){return Err(bad())}Ok(())
 }
 fn replay_inherited(t:&ArchiveTrust<'_>,key:&VerifyingKey,root:&VerifyingKey,constitution:Hash,bytes:&[u8],index:&PrefixIndex)->io::Result<EndorsementHead>{
 let head=replay_endorsements(t,key,root,constitution,bytes)?;
 let mut prior=None;
 for record in bytes.chunks_exact(ENDORSEMENT_RECORD_WIDTH){
 let raw=&record[..CHECKPOINT_WIDTH];let cp=decode_restart_checkpoint(t,key,root,constitution,raw,hash(raw))?;
 checkpoint_matches(index,&cp)?;
 if let Some(old)=&prior{monotonic_checkpoint(old,&cp)?;}
 prior=Some(cp);
 }Ok(head)
 }
 pub fn inspect_inherited_endorsements(path:&Path,t:&ArchiveTrust<'_>,key:&VerifyingKey,root:&VerifyingKey,constitution:Hash,expected:&EndorsementHead,evidence:&InheritanceEvidence<'_>)->io::Result<EndorsementHead>{
 let index=inheritance_index(t,key,root,constitution,evidence)?;
 let mut f=File::open(path)?;f.try_lock_shared().map_err(|_|bad())?;
 let b=read_bounded(&mut f,ENDORSEMENT_RECORD_WIDTH*ENDORSEMENT_LIMIT)?;
 let head=replay_inherited(t,key,root,constitution,&b,&index)?;
 if &head!=expected||read_bounded(&mut f,ENDORSEMENT_RECORD_WIDTH*ENDORSEMENT_LIMIT)?!=b{return Err(bad())}Ok(head)
 }
 pub fn retain_inherited_endorsement(path:&Path,t:&ArchiveTrust<'_>,key:&VerifyingKey,root:&VerifyingKey,constitution:Hash,expected:&EndorsementHead,evidence:&InheritanceEvidence<'_>,checkpoint:&[u8],endorsement:&[u8])->io::Result<EndorsementHead>{
 let index=inheritance_index(t,key,root,constitution,evidence)?;
 let mut f=OpenOptions::new().read(true).append(true).open(path)?;f.try_lock().map_err(|_|bad())?;
 let mut b=read_bounded(&mut f,ENDORSEMENT_RECORD_WIDTH*ENDORSEMENT_LIMIT)?;
 let head=replay_inherited(t,key,root,constitution,&b,&index)?;
 if &head!=expected||head.epoch>=ENDORSEMENT_LIMIT as u64{return Err(bad())}
 let pin=EndorsementPin{epoch:head.epoch+1,predecessor:head.tip,checkpoint:hash(checkpoint)};
 let tip=verify_endorsement(t,key,root,constitution,&pin,checkpoint,endorsement)?;
 let cp=decode_restart_checkpoint(t,key,root,constitution,checkpoint,pin.checkpoint)?;checkpoint_matches(&index,&cp)?;
 if let Some(last)=b.chunks_exact(ENDORSEMENT_RECORD_WIDTH).last(){let raw=&last[..CHECKPOINT_WIDTH];let old=decode_restart_checkpoint(t,key,root,constitution,raw,hash(raw))?;monotonic_checkpoint(&old,&cp)?;}
 if read_bounded(&mut f,ENDORSEMENT_RECORD_WIDTH*ENDORSEMENT_LIMIT)?!=b{return Err(bad())}
 let mut record=checkpoint.to_vec();record.extend(endorsement);f.write_all(&record)?;f.sync_all()?;b.extend(record);
 if read_bounded(&mut f,ENDORSEMENT_RECORD_WIDTH*ENDORSEMENT_LIMIT)?!=b{return Err(bad())}Ok(EndorsementHead{epoch:pin.epoch,tip})
 }


const SNAPSHOT_LIMITS:[usize;6]=[ENVELOPE_WIDTH,2*ANCHORED_LIMIT*ANCHORED_WIDTH,CUSTODY_CHAIN_LIMIT*CUSTODY_WIDTH,INTENT_LIMIT*INTENT_WIDTH,RECEIPT_WIDTH*RECEIPT_LIMIT,ENDORSEMENT_RECORD_WIDTH*ENDORSEMENT_LIMIT];
/// Descriptor-bound acquisition. All six cooperative locks remain held.
struct WitnessSnapshot{identity:Identity,paths:[std::path::PathBuf;2],files:Vec<File>,bytes:Vec<Vec<u8>>}
fn open_evidence(path:&Path,write:bool)->io::Result<File>{
 use rustix::fs::{open,OFlags,Mode};
 use std::os::unix::fs::MetadataExt;
 let flags=OFlags::CLOEXEC|OFlags::NOFOLLOW|OFlags::NONBLOCK|if write{OFlags::RDWR|OFlags::APPEND}else{OFlags::RDONLY};
 let f=File::from(open(path,flags,Mode::empty()).map_err(|e|io::Error::from_raw_os_error(e.raw_os_error()))?);
 let m=f.metadata()?;if !m.is_file()||m.nlink()!=1{return Err(bad())}Ok(f)
}
impl WitnessSnapshot{
 fn acquire(dir:&Path,receipt:&Path,ledger:&Path,write:bool)->io::Result<Self>{
 if !std::fs::symlink_metadata(dir)?.is_dir(){return Err(bad())}
 let identity=Identity::capture(&std::fs::canonicalize(dir)?)?;
 let mut files=Vec::new();
 // Acquire external receipt first, matching transaction writer lock order.
 let rf=open_evidence(receipt,false)?;rf.try_lock_shared().map_err(|_|bad())?;
 for name in GENESIS_FILES{let f=open_child(&identity.held[0],name,false)?;f.try_lock_shared().map_err(|_|bad())?;files.push(f);}
 files.push(rf);
 let ef=open_evidence(ledger,write)?;
 if write{ef.try_lock().map_err(|_|bad())?;}else{ef.try_lock_shared().map_err(|_|bad())?;}
 files.push(ef);
 let paths=[std::fs::canonicalize(receipt)?,std::fs::canonicalize(ledger)?];
 let mut bytes=Vec::new();for (f,limit) in files.iter_mut().zip(SNAPSHOT_LIMITS){bytes.push(read_bounded(f,limit)?)}
 let mut snap=Self{identity,paths,files,bytes};snap.validate()?;Ok(snap)
 }
 fn validate(&mut self)->io::Result<()>{
 use std::os::unix::fs::MetadataExt;
 self.identity.validate()?;
 let mut objects=Vec::new();
 for (i,f) in self.files.iter().enumerate(){
 let m=f.metadata()?;if !m.is_file()||m.nlink()!=1{return Err(bad())}
 let id=(m.dev(),m.ino());if objects.contains(&id){return Err(bad())}objects.push(id);
 if i<4{if !Identity::same(&m,&self.identity.held[i+1].metadata()?){return Err(bad())}}
 else{let p=std::fs::symlink_metadata(&self.paths[i-4])?;if !p.is_file()||p.nlink()!=1||!Identity::same(&m,&p){return Err(bad())}}
 }
 for (i,(f,limit)) in self.files.iter_mut().zip(SNAPSHOT_LIMITS).enumerate(){if read_bounded(f,limit)?!=self.bytes[i]{return Err(bad())}}
 Ok(())
 }
 fn index(&self,t:&ArchiveTrust<'_>,key:&VerifyingKey,root:&VerifyingKey,constitution:Hash)->io::Result<PrefixIndex>{
 let e=InheritanceEvidence{constitution:&self.bytes[0],sessions:&self.bytes[1],custody:&self.bytes[2],intents:&self.bytes[3],receipts:&self.bytes[4]};
 inheritance_index(t,key,root,constitution,&e)
 }
}
pub fn inspect_owned_endorsements(dir:&Path,receipt:&Path,ledger:&Path,t:&ArchiveTrust<'_>,key:&VerifyingKey,root:&VerifyingKey,constitution:Hash,expected:&EndorsementHead)->io::Result<EndorsementHead>{
 let mut s=WitnessSnapshot::acquire(dir,receipt,ledger,false)?;
 let index=s.index(t,key,root,constitution)?;
 let head=replay_inherited(t,key,root,constitution,&s.bytes[5],&index)?;
 if &head!=expected{return Err(bad())}s.validate()?;Ok(head)
}
pub fn retain_owned_endorsement(dir:&Path,receipt:&Path,ledger:&Path,t:&ArchiveTrust<'_>,key:&VerifyingKey,root:&VerifyingKey,constitution:Hash,expected:&EndorsementHead,checkpoint:&[u8],endorsement:&[u8])->io::Result<EndorsementHead>{
 retain_owned_inner(dir,receipt,ledger,t,key,root,constitution,expected,checkpoint,endorsement,||Ok(()))
}
fn retain_owned_inner(dir:&Path,receipt:&Path,ledger:&Path,t:&ArchiveTrust<'_>,key:&VerifyingKey,root:&VerifyingKey,constitution:Hash,expected:&EndorsementHead,checkpoint:&[u8],endorsement:&[u8],before_write:impl FnOnce()->io::Result<()>)->io::Result<EndorsementHead>{
 let mut s=WitnessSnapshot::acquire(dir,receipt,ledger,true)?;
 let index=s.index(t,key,root,constitution)?;
 let head=replay_inherited(t,key,root,constitution,&s.bytes[5],&index)?;
 if &head!=expected||head.epoch>=ENDORSEMENT_LIMIT as u64{return Err(bad())}
 let pin=EndorsementPin{epoch:head.epoch+1,predecessor:head.tip,checkpoint:hash(checkpoint)};
 let tip=verify_endorsement(t,key,root,constitution,&pin,checkpoint,endorsement)?;
 let cp=decode_restart_checkpoint(t,key,root,constitution,checkpoint,pin.checkpoint)?;checkpoint_matches(&index,&cp)?;
 if let Some(last)=s.bytes[5].chunks_exact(ENDORSEMENT_RECORD_WIDTH).last(){let raw=&last[..CHECKPOINT_WIDTH];let old=decode_restart_checkpoint(t,key,root,constitution,raw,hash(raw))?;monotonic_checkpoint(&old,&cp)?;}
 before_write()?;s.validate()?;
 let mut record=checkpoint.to_vec();record.extend(endorsement);
 s.files[5].write_all(&record)?;s.files[5].sync_all()?;s.bytes[5].extend(record);
 s.validate()?;Ok(EndorsementHead{epoch:pin.epoch,tip})
}


#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum EndorsementDisposition{Retained,Unchanged,Partial,CompleteUnconfirmed,Detached,Conflicting,Unreadable}
#[derive(Debug)]
pub struct EndorsementObservation{pub disposition:EndorsementDisposition,pub prior:EndorsementHead,pub candidate:EndorsementHead,pub observed_bytes:Option<usize>,pub observed_digest:Option<Hash>,pub synchronized:bool}
impl WitnessSnapshot{
 fn attached(&self)->io::Result<()>{
 use std::os::unix::fs::MetadataExt;
 self.identity.validate()?;
 let mut objects=Vec::new();
 for (i,f) in self.files.iter().enumerate(){
 let m=f.metadata()?;if !m.is_file()||m.nlink()!=1{return Err(bad())}
 let id=(m.dev(),m.ino());if objects.contains(&id){return Err(bad())}objects.push(id);
 if i<4{if !Identity::same(&m,&self.identity.held[i+1].metadata()?){return Err(bad())}}
 else{let p=std::fs::symlink_metadata(&self.paths[i-4])?;if !p.is_file()||p.nlink()!=1||!Identity::same(&m,&p){return Err(bad())}}
 }Ok(())
 }
}
/// Structured observation after an admitted append attempt. No outcome permits automatic retry.
pub fn reconcile_owned_endorsement(dir:&Path,receipt:&Path,ledger:&Path,t:&ArchiveTrust<'_>,key:&VerifyingKey,root:&VerifyingKey,constitution:Hash,expected:&EndorsementHead,checkpoint:&[u8],endorsement:&[u8])->io::Result<EndorsementObservation>{
 reconcile_endorsement_inner(dir,receipt,ledger,t,key,root,constitution,expected,checkpoint,endorsement,|_|Ok(()),|f,r|f.write_all(r))
}
fn reconcile_endorsement_inner(dir:&Path,receipt:&Path,ledger:&Path,t:&ArchiveTrust<'_>,key:&VerifyingKey,root:&VerifyingKey,constitution:Hash,expected:&EndorsementHead,checkpoint:&[u8],endorsement:&[u8],interrupt:impl Fn(u8)->io::Result<()>,write:impl FnOnce(&mut File,&[u8])->io::Result<()>)->io::Result<EndorsementObservation>{
 reconcile_registered_inner(dir,receipt,ledger,t,key,root,constitution,expected,checkpoint,endorsement,|_,_,_,_|Ok(()),interrupt,write)
}
fn reconcile_registered_inner(dir:&Path,receipt:&Path,ledger:&Path,t:&ArchiveTrust<'_>,key:&VerifyingKey,root:&VerifyingKey,constitution:Hash,expected:&EndorsementHead,checkpoint:&[u8],endorsement:&[u8],admit:impl FnOnce(&mut WitnessSnapshot,&EndorsementHead,&EndorsementHead,&[u8])->io::Result<()>,interrupt:impl Fn(u8)->io::Result<()>,write:impl FnOnce(&mut File,&[u8])->io::Result<()>)->io::Result<EndorsementObservation>{
 let mut s=WitnessSnapshot::acquire(dir,receipt,ledger,true)?;
 let index=s.index(t,key,root,constitution)?;
 let prior=replay_inherited(t,key,root,constitution,&s.bytes[5],&index)?;
 if &prior!=expected||prior.epoch>=ENDORSEMENT_LIMIT as u64{return Err(bad())}
 let pin=EndorsementPin{epoch:prior.epoch+1,predecessor:prior.tip,checkpoint:hash(checkpoint)};
 let tip=verify_endorsement(t,key,root,constitution,&pin,checkpoint,endorsement)?;
 let cp=decode_restart_checkpoint(t,key,root,constitution,checkpoint,pin.checkpoint)?;checkpoint_matches(&index,&cp)?;
 if let Some(last)=s.bytes[5].chunks_exact(ENDORSEMENT_RECORD_WIDTH).last(){let raw=&last[..CHECKPOINT_WIDTH];let old=decode_restart_checkpoint(t,key,root,constitution,raw,hash(raw))?;monotonic_checkpoint(&old,&cp)?;}
 s.validate()?;
 let candidate=EndorsementHead{epoch:pin.epoch,tip};
 let mut record=checkpoint.to_vec();record.extend(endorsement);
 admit(&mut s,&prior,&candidate,&record)?;
 let baseline=s.bytes[5].clone();let mut full=baseline.clone();full.extend(&record);
 let mut synchronized=false;
 let attempt=(||->io::Result<()>{interrupt(0)?;s.validate()?;write(&mut s.files[5],&record)?;interrupt(1)?;s.files[5].sync_all()?;synchronized=true;interrupt(2)?;Ok(())})();
 let observed=read_bounded(&mut s.files[5],SNAPSHOT_LIMITS[5]).ok();
 let attached=s.attached().is_ok();
 let mut other_ok=true;for i in 0..5{if read_bounded(&mut s.files[i],SNAPSHOT_LIMITS[i]).ok().as_ref()!=Some(&s.bytes[i]){other_ok=false;}}
 let disposition=match observed.as_ref(){
 None=>EndorsementDisposition::Unreadable,
 Some(_) if !attached=>EndorsementDisposition::Detached,
 Some(_) if !other_ok=>EndorsementDisposition::Conflicting,
 Some(b) if b==&baseline=>EndorsementDisposition::Unchanged,
 Some(b) if b==&full=>{s.bytes[5]=full.clone();if attempt.is_ok()&&synchronized&&s.validate().is_ok(){EndorsementDisposition::Retained}else{EndorsementDisposition::CompleteUnconfirmed}},
 Some(b) if b.len()>baseline.len()&&b.len()<full.len()&&full.starts_with(b)=>EndorsementDisposition::Partial,
 Some(_)=>EndorsementDisposition::Conflicting,
 };
 Ok(EndorsementObservation{disposition,prior,candidate,observed_bytes:observed.as_ref().map(Vec::len),observed_digest:observed.as_ref().map(|b|hash(b)),synchronized})
}


pub const ATTEMPT_WIDTH:usize=256;
pub const ATTEMPT_LIMIT:usize=ENDORSEMENT_LIMIT;
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct AttemptHead{pub count:u64,pub tip:Hash}
/// The root authorizes a single exact successor from a fixed prior ledger head.
pub struct AttemptPin{pub prior:EndorsementHead,pub candidate:EndorsementHead,pub record:Hash}
fn attempt_body(constitution:Hash,head:&AttemptHead,pin:&AttemptPin)->io::Result<Vec<u8>>{
 if constitution==[0;32]||head.count>=ATTEMPT_LIMIT as u64||pin.prior.epoch>=ENDORSEMENT_LIMIT as u64||pin.candidate.epoch!=pin.prior.epoch+1||pin.candidate.tip==[0;32]||pin.record==[0;32]||(head.count==0)!=(head.tip==[0;32])||(pin.prior.epoch==0)!=(pin.prior.tip==[0;32]){return Err(bad())}
 let mut b=b"QZATT\0\x01\0".to_vec();b.extend(constitution);b.extend((head.count+1).to_be_bytes());b.extend(head.tip);
 b.extend(pin.prior.epoch.to_be_bytes());b.extend(pin.prior.tip);b.extend(pin.candidate.epoch.to_be_bytes());b.extend(pin.candidate.tip);b.extend(pin.record);Ok(b)
}
fn attempt_message(b:&[u8])->Vec<u8>{let mut m=b"QUARTZ/G238/ATTEMPT\0".to_vec();m.extend(b);m}
pub fn attempt_signing_message(constitution:Hash,head:&AttemptHead,pin:&AttemptPin)->io::Result<Vec<u8>>{Ok(attempt_message(&attempt_body(constitution,head,pin)?))}
fn attempt_root(t:&ArchiveTrust<'_>,key:&VerifyingKey,root:&VerifyingKey)->io::Result<()>{
 let roles=[t.trust.writer,t.trust.witnesses[0],t.trust.witnesses[1],t.trust.witnesses[2],*t.trust.journal_authority,*t.trust.archive_authority,t.observer,t.authority,t.anchor,t.custodian,*key];
 if root.is_weak()||roles.contains(root){return Err(bad())}Ok(())
}
fn replay_attempts(t:&ArchiveTrust<'_>,key:&VerifyingKey,root:&VerifyingKey,constitution:Hash,bytes:&[u8])->io::Result<(AttemptHead,Option<EndorsementHead>)>{
 attempt_root(t,key,root)?;
 if bytes.len()>ATTEMPT_WIDTH*ATTEMPT_LIMIT||bytes.len()%ATTEMPT_WIDTH!=0{return Err(bad())}
 let mut head=AttemptHead{count:0,tip:[0;32]};let mut previous:Option<EndorsementHead>=None;
 for r in bytes.chunks_exact(ATTEMPT_WIDTH){
 let p=AttemptPin{prior:EndorsementHead{epoch:u64::from_be_bytes(r[80..88].try_into().unwrap()),tip:r[88..120].try_into().unwrap()},candidate:EndorsementHead{epoch:u64::from_be_bytes(r[120..128].try_into().unwrap()),tip:r[128..160].try_into().unwrap()},record:r[160..192].try_into().unwrap()};
 // First registration may bootstrap a previously qualified nonzero endorsement ledger.
 // Thereafter only the exact preceding candidate may authorize a new attempt.
 if let Some(last)=&previous{if &p.prior!=last{return Err(bad())}}
 let b=attempt_body(constitution,&head,&p)?;
 if b.as_slice()!=&r[..192]{return Err(bad())}
 root.verify_strict(&attempt_message(&b),&Signature::from_bytes(&r[192..].try_into().unwrap())).map_err(|_|bad())?;
 head=AttemptHead{count:head.count+1,tip:hash(r)};previous=Some(p.candidate);
 }Ok((head,previous))
}
fn attempt_attached(path:&Path,f:&File)->io::Result<()>{
 use std::os::unix::fs::MetadataExt;
 let m=std::fs::symlink_metadata(path)?;let held=f.metadata()?;
 if !m.is_file()||m.nlink()!=1||held.nlink()!=1||!Identity::same(&m,&held){return Err(bad())}Ok(())
}
pub fn inspect_attempts(path:&Path,t:&ArchiveTrust<'_>,key:&VerifyingKey,root:&VerifyingKey,constitution:Hash,expected:&AttemptHead)->io::Result<AttemptHead>{
 let mut f=open_evidence(path,false)?;f.try_lock_shared().map_err(|_|bad())?;
 let b=read_bounded(&mut f,ATTEMPT_WIDTH*ATTEMPT_LIMIT)?;let (h,_)=replay_attempts(t,key,root,constitution,&b)?;
 if &h!=expected||read_bounded(&mut f,ATTEMPT_WIDTH*ATTEMPT_LIMIT)?!=b{return Err(bad())}attempt_attached(path,&f)?;Ok(h)
}
#[derive(Debug)]
pub struct RegisteredObservation{pub attempt:AttemptHead,pub observation:EndorsementObservation}
/// Consumes signed authority before endorsement mutation. Any error can leave
/// an attempt record persisted; no error or disposition authorizes a retry.
pub fn reconcile_registered_endorsement(dir:&Path,receipt:&Path,ledger:&Path,attempts:&Path,t:&ArchiveTrust<'_>,key:&VerifyingKey,root:&VerifyingKey,constitution:Hash,expected:&EndorsementHead,attempt_head:&AttemptHead,checkpoint:&[u8],endorsement:&[u8],signature:[u8;64])->io::Result<RegisteredObservation>{
 registered_inner(dir,receipt,ledger,attempts,t,key,root,constitution,expected,attempt_head,checkpoint,endorsement,signature,|_|Ok(()),|f,r|f.write_all(r))
}
fn registered_inner(dir:&Path,receipt:&Path,ledger:&Path,attempts:&Path,t:&ArchiveTrust<'_>,key:&VerifyingKey,root:&VerifyingKey,constitution:Hash,expected:&EndorsementHead,attempt_head:&AttemptHead,checkpoint:&[u8],endorsement:&[u8],signature:[u8;64],interrupt:impl Fn(u8)->io::Result<()>,write:impl FnOnce(&mut File,&[u8])->io::Result<()>)->io::Result<RegisteredObservation>{
 registered_bound_inner(dir,receipt,ledger,attempts,t,key,root,constitution,expected,attempt_head,checkpoint,endorsement,signature,None,interrupt,write)
}
fn registered_bound_inner(dir:&Path,receipt:&Path,ledger:&Path,attempts:&Path,t:&ArchiveTrust<'_>,key:&VerifyingKey,root:&VerifyingKey,constitution:Hash,expected:&EndorsementHead,attempt_head:&AttemptHead,checkpoint:&[u8],endorsement:&[u8],signature:[u8;64],binding:Option<&RegistryBinding>,interrupt:impl Fn(u8)->io::Result<()>,write:impl FnOnce(&mut File,&[u8])->io::Result<()>)->io::Result<RegisteredObservation>{
 // Exclusive attempt lease remains held through the whole endorsement observation.
 let mut af=open_evidence(attempts,true)?;af.try_lock().map_err(|_|bad())?;
 let mut ab=read_bounded(&mut af,ATTEMPT_WIDTH*ATTEMPT_LIMIT)?;
 let (head,last)=replay_attempts(t,key,root,constitution,&ab)?;
 if &head!=attempt_head||head.count>=ATTEMPT_LIMIT as u64{return Err(bad())}
 if let Some(last)=last{if &last!=expected{return Err(bad())}}
 let mut consumed=None;
 let observation=reconcile_registered_inner(dir,receipt,ledger,t,key,root,constitution,expected,checkpoint,endorsement,|s,prior,candidate,record|{
 let m=af.metadata()?;for f in &s.files{if Identity::same(&m,&f.metadata()?){return Err(bad())}}
 attempt_attached(attempts,&af)?;
 if let Some(b)=binding{validate_bound_registry(b,s,&af,&ab,prior)?;}
 let pin=AttemptPin{prior:prior.clone(),candidate:candidate.clone(),record:hash(record)};
 let mut frame=attempt_body(constitution,&head,&pin)?;
 root.verify_strict(&attempt_message(&frame),&Signature::from_bytes(&signature)).map_err(|_|bad())?;
 frame.extend(signature);
 if read_bounded(&mut af,ATTEMPT_WIDTH*ATTEMPT_LIMIT)?!=ab{return Err(bad())}
 s.validate()?;af.write_all(&frame)?;af.sync_all()?;ab.extend(&frame);
 attempt_attached(attempts,&af)?;if read_bounded(&mut af,ATTEMPT_WIDTH*ATTEMPT_LIMIT)?!=ab{return Err(bad())}
 consumed=Some(AttemptHead{count:head.count+1,tip:hash(&frame)});Ok(())
 },interrupt,write)?;
 attempt_attached(attempts,&af)?;if read_bounded(&mut af,ATTEMPT_WIDTH*ATTEMPT_LIMIT)?!=ab{return Err(bad())}
 Ok(RegisteredObservation{attempt:consumed.ok_or_else(bad)?,observation})
}


pub const REGISTRY_BINDING_WIDTH:usize=344;
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct RegistryBinding{pub namespace:Hash,pub objects:[(u64,u64);8],pub initial_endorsement:EndorsementHead,pub initial_attempt:AttemptHead}
fn registry_body(constitution:Hash,b:&RegistryBinding)->io::Result<Vec<u8>>{
 if constitution==[0;32]||b.namespace==[0;32]||b.initial_attempt.count!=0||b.initial_attempt.tip!=[0;32]||b.initial_endorsement.epoch>ENDORSEMENT_LIMIT as u64||(b.initial_endorsement.epoch==0)!=(b.initial_endorsement.tip==[0;32]){return Err(bad())}
 if b.objects.iter().enumerate().any(|(i,x)|b.objects[..i].contains(x)){return Err(bad())}
 let mut v=b"QZREG\0\x01\0".to_vec();v.extend(constitution);v.extend(b.namespace);
 for (d,i) in b.objects{v.extend(d.to_be_bytes());v.extend(i.to_be_bytes());}
 v.extend(b.initial_endorsement.epoch.to_be_bytes());v.extend(b.initial_endorsement.tip);
 v.extend(b.initial_attempt.count.to_be_bytes());v.extend(b.initial_attempt.tip);Ok(v)
}
fn registry_message(body:&[u8])->Vec<u8>{let mut m=b"QUARTZ/G239/REGISTRY\0".to_vec();m.extend(body);m}
pub fn registry_signing_message(constitution:Hash,b:&RegistryBinding)->io::Result<Vec<u8>>{Ok(registry_message(&registry_body(constitution,b)?))}
pub fn assemble_registry_binding(t:&ArchiveTrust<'_>,key:&VerifyingKey,root:&VerifyingKey,constitution:Hash,b:&RegistryBinding,signature:[u8;64])->io::Result<Vec<u8>>{
 attempt_root(t,key,root)?;let mut body=registry_body(constitution,b)?;
 root.verify_strict(&registry_message(&body),&Signature::from_bytes(&signature)).map_err(|_|bad())?;
 body.extend(signature);Ok(body)
}
fn verify_registry_binding(t:&ArchiveTrust<'_>,key:&VerifyingKey,root:&VerifyingKey,constitution:Hash,raw:&[u8],expected:Hash)->io::Result<RegistryBinding>{
 if raw.len()!=REGISTRY_BINDING_WIDTH||hash(raw)!=expected{return Err(bad())}
 let objects=std::array::from_fn(|i|(u64::from_be_bytes(raw[72+i*16..80+i*16].try_into().unwrap()),u64::from_be_bytes(raw[80+i*16..88+i*16].try_into().unwrap())));
 let b=RegistryBinding{namespace:raw[40..72].try_into().unwrap(),objects,initial_endorsement:EndorsementHead{epoch:u64::from_be_bytes(raw[200..208].try_into().unwrap()),tip:raw[208..240].try_into().unwrap()},initial_attempt:AttemptHead{count:u64::from_be_bytes(raw[240..248].try_into().unwrap()),tip:raw[248..280].try_into().unwrap()}};
 if assemble_registry_binding(t,key,root,constitution,&b,raw[280..].try_into().unwrap())?.as_slice()!=raw{return Err(bad())}Ok(b)
}
fn registry_objects(s:&WitnessSnapshot,af:&File)->io::Result<[(u64,u64);8]>{
 use std::os::unix::fs::MetadataExt;
 let mut v=Vec::new();for f in std::iter::once(&s.identity.held[0]).chain(s.files.iter()).chain(std::iter::once(af)){
 let m=f.metadata()?;v.push((m.dev(),m.ino()));}
 v.try_into().map_err(|_|bad())
}
/// Read-only enrollment observation; caller chooses and independently pins a unique namespace.
pub fn capture_registry_binding(dir:&Path,receipt:&Path,ledger:&Path,attempts:&Path,t:&ArchiveTrust<'_>,key:&VerifyingKey,root:&VerifyingKey,constitution:Hash,namespace:Hash,expected:&EndorsementHead)->io::Result<RegistryBinding>{
 let mut af=open_evidence(attempts,false)?;af.try_lock_shared().map_err(|_|bad())?;
 let mut s=WitnessSnapshot::acquire(dir,receipt,ledger,false)?;
 let index=s.index(t,key,root,constitution)?;let eh=replay_inherited(t,key,root,constitution,&s.bytes[5],&index)?;
 let ab=read_bounded(&mut af,ATTEMPT_WIDTH*ATTEMPT_LIMIT)?;if &eh!=expected||!ab.is_empty(){return Err(bad())}
 let binding=RegistryBinding{namespace,objects:registry_objects(&s,&af)?,initial_endorsement:eh,initial_attempt:AttemptHead{count:0,tip:[0;32]}};
 registry_body(constitution,&binding)?;s.validate()?;attempt_attached(attempts,&af)?;
 if !read_bounded(&mut af,ATTEMPT_WIDTH*ATTEMPT_LIMIT)?.is_empty(){return Err(bad())}Ok(binding)
}
fn validate_bound_registry(binding:&RegistryBinding,s:&WitnessSnapshot,af:&File,ab:&[u8],expected:&EndorsementHead)->io::Result<()>{
 if registry_objects(s,af)?!=binding.objects{return Err(bad())}
 if ab.is_empty(){if expected!=&binding.initial_endorsement{return Err(bad())}}
 else{let first=EndorsementHead{epoch:u64::from_be_bytes(ab[80..88].try_into().unwrap()),tip:ab[88..120].try_into().unwrap()};if first!=binding.initial_endorsement{return Err(bad())}}
 Ok(())
}
pub fn reconcile_bound_endorsement(dir:&Path,receipt:&Path,ledger:&Path,attempts:&Path,t:&ArchiveTrust<'_>,key:&VerifyingKey,root:&VerifyingKey,constitution:Hash,binding:&[u8],binding_pin:Hash,expected:&EndorsementHead,attempt_head:&AttemptHead,checkpoint:&[u8],endorsement:&[u8],signature:[u8;64])->io::Result<RegisteredObservation>{
 bound_inner(dir,receipt,ledger,attempts,t,key,root,constitution,binding,binding_pin,expected,attempt_head,checkpoint,endorsement,signature,|_|Ok(()),|f,r|f.write_all(r))
}
fn bound_inner(dir:&Path,receipt:&Path,ledger:&Path,attempts:&Path,t:&ArchiveTrust<'_>,key:&VerifyingKey,root:&VerifyingKey,constitution:Hash,binding:&[u8],binding_pin:Hash,expected:&EndorsementHead,attempt_head:&AttemptHead,checkpoint:&[u8],endorsement:&[u8],signature:[u8;64],interrupt:impl Fn(u8)->io::Result<()>,write:impl FnOnce(&mut File,&[u8])->io::Result<()>)->io::Result<RegisteredObservation>{
 let binding=verify_registry_binding(t,key,root,constitution,binding,binding_pin)?;
 registered_bound_inner(dir,receipt,ledger,attempts,t,key,root,constitution,expected,attempt_head,checkpoint,endorsement,signature,Some(&binding),interrupt,write)
}


pub const REGISTRY_WITNESS_WIDTH:usize=384;
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct RegistryWitnessPin{pub binding:Hash,pub attempt:AttemptHead,pub endorsement:EndorsementHead,pub epoch:u64,pub predecessor:Hash}
fn registry_witness_body(constitution:Hash,p:&RegistryWitnessPin)->io::Result<Vec<u8>>{
 if constitution==[0;32]||p.binding==[0;32]||p.epoch==0||(p.epoch==1)!=(p.predecessor==[0;32])||p.attempt.count>ATTEMPT_LIMIT as u64||p.endorsement.epoch>ENDORSEMENT_LIMIT as u64||(p.attempt.count==0)!=(p.attempt.tip==[0;32])||(p.endorsement.epoch==0)!=(p.endorsement.tip==[0;32]){return Err(bad())}
 let mut b=b"QZRW\0\x01\0\0".to_vec();b.extend(constitution);b.extend(p.binding);b.extend(p.attempt.count.to_be_bytes());b.extend(p.attempt.tip);b.extend(p.endorsement.epoch.to_be_bytes());b.extend(p.endorsement.tip);b.extend(p.epoch.to_be_bytes());b.extend(p.predecessor);Ok(b)
}
pub fn registry_witness_messages(t:&ArchiveTrust<'_>,key:&VerifyingKey,root:&VerifyingKey,constitution:Hash,binding:&[u8],p:&RegistryWitnessPin)->io::Result<[Vec<u8>;3]>{
 verify_registry_binding(t,key,root,constitution,binding,p.binding)?;
 let w=&t.trust.witnesses;
 if w.iter().enumerate().any(|(i,k)|k.is_weak()||w[..i].contains(k)){return Err(bad())}
 let body=registry_witness_body(constitution,p)?;
 Ok(std::array::from_fn(|i|{let mut m=b"QUARTZ/G241/REGISTRY-WITNESS\0".to_vec();m.push(i as u8);for k in w{m.extend(k.as_bytes());}m.extend(&body);m}))
}
pub fn assemble_registry_witness(t:&ArchiveTrust<'_>,key:&VerifyingKey,root:&VerifyingKey,constitution:Hash,binding:&[u8],p:&RegistryWitnessPin,sigs:[[u8;64];3])->io::Result<Vec<u8>>{
 let messages=registry_witness_messages(t,key,root,constitution,binding,p)?;
 let mut b=registry_witness_body(constitution,p)?;
 for i in 0..3{t.trust.witnesses[i].verify_strict(&messages[i],&Signature::from_bytes(&sigs[i])).map_err(|_|bad())?;b.extend(sigs[i]);}Ok(b)
}
pub fn verify_registry_witness(t:&ArchiveTrust<'_>,key:&VerifyingKey,root:&VerifyingKey,constitution:Hash,binding:&[u8],p:&RegistryWitnessPin,raw:&[u8],fixed:Hash)->io::Result<Hash>{
 if raw.len()!=REGISTRY_WITNESS_WIDTH||hash(raw)!=fixed{return Err(bad())}
 let sigs=std::array::from_fn(|i|raw[192+i*64..256+i*64].try_into().unwrap());
 if assemble_registry_witness(t,key,root,constitution,binding,p,sigs)?.as_slice()!=raw{return Err(bad())}Ok(fixed)
}
/// Read-only observation, including a consumed but not yet retained successor.
pub fn inspect_witnessed_registry(dir:&Path,receipt:&Path,ledger:&Path,attempts:&Path,t:&ArchiveTrust<'_>,key:&VerifyingKey,root:&VerifyingKey,constitution:Hash,binding:&[u8],p:&RegistryWitnessPin,raw:&[u8],fixed:Hash)->io::Result<bool>{
 verify_registry_witness(t,key,root,constitution,binding,p,raw,fixed)?;
 let b=verify_registry_binding(t,key,root,constitution,binding,p.binding)?;
 let mut af=open_evidence(attempts,false)?;af.try_lock_shared().map_err(|_|bad())?;
 let mut s=WitnessSnapshot::acquire(dir,receipt,ledger,false)?;
 let index=s.index(t,key,root,constitution)?;
 let eh=replay_inherited(t,key,root,constitution,&s.bytes[5],&index)?;
 let ab=read_bounded(&mut af,ATTEMPT_WIDTH*ATTEMPT_LIMIT)?;
 let (ah,last)=replay_attempts(t,key,root,constitution,&ab)?;
 if eh!=p.endorsement||ah!=p.attempt{return Err(bad())}
 validate_bound_registry(&b,&s,&af,&ab,&eh)?;
 // Authenticate each completed registered record against its exact ledger slot.
 let mut pending=false;
 for (i,r) in ab.chunks_exact(ATTEMPT_WIDTH).enumerate(){
 let prior=EndorsementHead{epoch:u64::from_be_bytes(r[80..88].try_into().unwrap()),tip:r[88..120].try_into().unwrap()};
 let candidate=EndorsementHead{epoch:u64::from_be_bytes(r[120..128].try_into().unwrap()),tip:r[128..160].try_into().unwrap()};
 let prior_tip=if prior.epoch==0{[0;32]}else{let j=(prior.epoch as usize-1)*ENDORSEMENT_RECORD_WIDTH;hash(&s.bytes[5].get(j+CHECKPOINT_WIDTH..j+ENDORSEMENT_RECORD_WIDTH).ok_or_else(bad)?)};
 if prior_tip!=prior.tip{return Err(bad())}
 if candidate.epoch>eh.epoch{
 if i+1!=ah.count as usize||prior!=eh{return Err(bad())}pending=true;
 }else{
 let j=(candidate.epoch as usize-1)*ENDORSEMENT_RECORD_WIDTH;
 let rec=s.bytes[5].get(j..j+ENDORSEMENT_RECORD_WIDTH).ok_or_else(bad)?;
 if hash(rec)!=r[160..192]||hash(&rec[CHECKPOINT_WIDTH..])!=candidate.tip{return Err(bad())}
 }
 }
 if !pending{if let Some(last)=last{if last!=eh{return Err(bad())}}}
 s.validate()?;attempt_attached(attempts,&af)?;
 if read_bounded(&mut af,ATTEMPT_WIDTH*ATTEMPT_LIMIT)?!=ab{return Err(bad())}
 Ok(pending)
}


pub const WITNESSED_ATTEMPT_WIDTH:usize=320;
/// New format is deliberately incompatible with legacy 256-byte attempt frames.
fn witnessed_attempt_body(constitution:Hash,head:&AttemptHead,pin:&AttemptPin,binding:Hash,witness:Hash)->io::Result<Vec<u8>>{
 if binding==[0;32]||witness==[0;32]{return Err(bad())}
 let mut b=attempt_body(constitution,head,pin)?;b[..8].copy_from_slice(b"QZATT\0\x02\0");b.extend(binding);b.extend(witness);Ok(b)
}
fn witnessed_attempt_message(body:&[u8])->Vec<u8>{let mut m=b"QUARTZ/G242/WITNESSED-ATTEMPT\0".to_vec();m.extend(body);m}
pub fn witnessed_attempt_signing_message(constitution:Hash,head:&AttemptHead,pin:&AttemptPin,binding:Hash,witness:Hash)->io::Result<Vec<u8>>{Ok(witnessed_attempt_message(&witnessed_attempt_body(constitution,head,pin,binding,witness)?))}
fn replay_witnessed_attempts(t:&ArchiveTrust<'_>,key:&VerifyingKey,root:&VerifyingKey,constitution:Hash,binding:&RegistryBinding,binding_pin:Hash,ab:&[u8],endorsements:&[u8],eh:&EndorsementHead)->io::Result<(AttemptHead,bool)>{
 attempt_root(t,key,root)?;
 if ab.len()>WITNESSED_ATTEMPT_WIDTH*ATTEMPT_LIMIT||ab.len()%WITNESSED_ATTEMPT_WIDTH!=0{return Err(bad())}
 let mut ah=AttemptHead{count:0,tip:[0;32]};let mut prior=binding.initial_endorsement.clone();let mut pending=false;
 let at_epoch=|epoch:u64|->io::Result<Hash>{if epoch==0{return Ok([0;32])}let j=(epoch as usize-1)*ENDORSEMENT_RECORD_WIDTH;Ok(hash(endorsements.get(j+CHECKPOINT_WIDTH..j+ENDORSEMENT_RECORD_WIDTH).ok_or_else(bad)?))};
 if prior.epoch>eh.epoch||at_epoch(prior.epoch)?!=prior.tip{return Err(bad())}
 for r in ab.chunks_exact(WITNESSED_ATTEMPT_WIDTH){
 let p=AttemptPin{prior:EndorsementHead{epoch:u64::from_be_bytes(r[80..88].try_into().unwrap()),tip:r[88..120].try_into().unwrap()},candidate:EndorsementHead{epoch:u64::from_be_bytes(r[120..128].try_into().unwrap()),tip:r[128..160].try_into().unwrap()},record:r[160..192].try_into().unwrap()};
 if pending||p.prior!=prior||at_epoch(prior.epoch)?!=prior.tip{return Err(bad())}
 let witness:Hash=r[224..256].try_into().unwrap();
 let body=witnessed_attempt_body(constitution,&ah,&p,binding_pin,witness)?;
 if body.as_slice()!=&r[..256]{return Err(bad())}
 root.verify_strict(&witnessed_attempt_message(&body),&Signature::from_bytes(&r[256..].try_into().unwrap())).map_err(|_|bad())?;
 if p.candidate.epoch>eh.epoch{if p.prior!=*eh{return Err(bad())}pending=true;}
 else{let j=(p.candidate.epoch as usize-1)*ENDORSEMENT_RECORD_WIDTH;let rec=endorsements.get(j..j+ENDORSEMENT_RECORD_WIDTH).ok_or_else(bad)?;if hash(rec)!=p.record||at_epoch(p.candidate.epoch)?!=p.candidate.tip{return Err(bad())}}
 prior=p.candidate;ah=AttemptHead{count:ah.count+1,tip:hash(r)};
 }
 if !pending&&prior!=*eh{return Err(bad())}Ok((ah,pending))
}
pub fn reconcile_witnessed_endorsement(dir:&Path,receipt:&Path,ledger:&Path,attempts:&Path,t:&ArchiveTrust<'_>,key:&VerifyingKey,root:&VerifyingKey,constitution:Hash,binding:&[u8],p:&RegistryWitnessPin,witness:&[u8],fixed:Hash,checkpoint:&[u8],endorsement:&[u8],signature:[u8;64])->io::Result<RegisteredObservation>{
 reconcile_witnessed_inner(dir,receipt,ledger,attempts,t,key,root,constitution,binding,p,witness,fixed,checkpoint,endorsement,signature,|_|Ok(()),|f,r|f.write_all(r))
}
fn reconcile_witnessed_inner(dir:&Path,receipt:&Path,ledger:&Path,attempts:&Path,t:&ArchiveTrust<'_>,key:&VerifyingKey,root:&VerifyingKey,constitution:Hash,binding:&[u8],p:&RegistryWitnessPin,witness:&[u8],fixed:Hash,checkpoint:&[u8],endorsement:&[u8],signature:[u8;64],interrupt:impl Fn(u8)->io::Result<()>,write:impl FnOnce(&mut File,&[u8])->io::Result<()>)->io::Result<RegisteredObservation>{
 verify_registry_witness(t,key,root,constitution,binding,p,witness,fixed)?;
 let b=verify_registry_binding(t,key,root,constitution,binding,p.binding)?;
 let mut af=open_evidence(attempts,true)?;af.try_lock().map_err(|_|bad())?;
 let limit=WITNESSED_ATTEMPT_WIDTH*ATTEMPT_LIMIT;
 let mut ab=read_bounded(&mut af,limit)?;let mut consumed=None;
 let observation=reconcile_registered_inner(dir,receipt,ledger,t,key,root,constitution,&p.endorsement,checkpoint,endorsement,|s,prior,candidate,record|{
 attempt_attached(attempts,&af)?;if registry_objects(s,&af)?!=b.objects{return Err(bad())}
 let (ah,pending)=replay_witnessed_attempts(t,key,root,constitution,&b,p.binding,&ab,&s.bytes[5],prior)?;
 if pending||ah!=p.attempt||ah.count>=ATTEMPT_LIMIT as u64{return Err(bad())}
 let pin=AttemptPin{prior:prior.clone(),candidate:candidate.clone(),record:hash(record)};
 let mut frame=witnessed_attempt_body(constitution,&ah,&pin,p.binding,fixed)?;
 root.verify_strict(&witnessed_attempt_message(&frame),&Signature::from_bytes(&signature)).map_err(|_|bad())?;
 frame.extend(signature);
 if read_bounded(&mut af,limit)?!=ab{return Err(bad())}
 s.validate()?;af.write_all(&frame)?;af.sync_all()?;ab.extend(&frame);
 attempt_attached(attempts,&af)?;if read_bounded(&mut af,limit)?!=ab{return Err(bad())}
 consumed=Some(AttemptHead{count:ah.count+1,tip:hash(&frame)});Ok(())
 },interrupt,write)?;
 attempt_attached(attempts,&af)?;if read_bounded(&mut af,limit)?!=ab{return Err(bad())}
 Ok(RegisteredObservation{attempt:consumed.ok_or_else(bad)?,observation})
}
pub fn inspect_witnessed_attempts(dir:&Path,receipt:&Path,ledger:&Path,attempts:&Path,t:&ArchiveTrust<'_>,key:&VerifyingKey,root:&VerifyingKey,constitution:Hash,binding:&[u8],p:&RegistryWitnessPin,witness:&[u8],fixed:Hash)->io::Result<bool>{
 verify_registry_witness(t,key,root,constitution,binding,p,witness,fixed)?;
 let b=verify_registry_binding(t,key,root,constitution,binding,p.binding)?;
 let mut af=open_evidence(attempts,false)?;af.try_lock_shared().map_err(|_|bad())?;
 let mut s=WitnessSnapshot::acquire(dir,receipt,ledger,false)?;
 let index=s.index(t,key,root,constitution)?;let eh=replay_inherited(t,key,root,constitution,&s.bytes[5],&index)?;
 let limit=WITNESSED_ATTEMPT_WIDTH*ATTEMPT_LIMIT;let ab=read_bounded(&mut af,limit)?;
 let (ah,pending)=replay_witnessed_attempts(t,key,root,constitution,&b,p.binding,&ab,&s.bytes[5],&eh)?;
 if ah!=p.attempt||eh!=p.endorsement||registry_objects(&s,&af)?!=b.objects{return Err(bad())}
 s.validate()?;attempt_attached(attempts,&af)?;if read_bounded(&mut af,limit)?!=ab{return Err(bad())}Ok(pending)
}


pub const ARCHIVED_ATTEMPT_WIDTH:usize=WITNESSED_ATTEMPT_WIDTH+REGISTRY_WITNESS_WIDTH;
fn replay_archived_attempts(t:&ArchiveTrust<'_>,key:&VerifyingKey,root:&VerifyingKey,constitution:Hash,binding:&RegistryBinding,binding_raw:&[u8],binding_pin:Hash,ab:&[u8],endorsements:&[u8],eh:&EndorsementHead)->io::Result<(AttemptHead,Hash,bool)>{
 if ab.len()>ARCHIVED_ATTEMPT_WIDTH*ATTEMPT_LIMIT||ab.len()%ARCHIVED_ATTEMPT_WIDTH!=0{return Err(bad())}
 let mut frames=Vec::with_capacity(ab.len()/ARCHIVED_ATTEMPT_WIDTH*WITNESSED_ATTEMPT_WIDTH);
 let mut head=AttemptHead{count:0,tip:[0;32]};let mut previous=[0;32];
 for pair in ab.chunks_exact(ARCHIVED_ATTEMPT_WIDTH){
 let r=&pair[..WITNESSED_ATTEMPT_WIDTH];let w=&pair[WITNESSED_ATTEMPT_WIDTH..];
 let prior=EndorsementHead{epoch:u64::from_be_bytes(r[80..88].try_into().unwrap()),tip:r[88..120].try_into().unwrap()};
 let p=RegistryWitnessPin{binding:binding_pin,attempt:head.clone(),endorsement:prior,epoch:head.count+1,predecessor:previous};
 let digest:Hash=r[224..256].try_into().unwrap();
 verify_registry_witness(t,key,root,constitution,binding_raw,&p,w,digest)?;
 frames.extend(r);head=AttemptHead{count:head.count+1,tip:hash(r)};previous=digest;
 }
 let (actual,pending)=replay_witnessed_attempts(t,key,root,constitution,binding,binding_pin,&frames,endorsements,eh)?;
 if actual!=head{return Err(bad())}Ok((head,previous,pending))
}
/// The witness envelope and signed attempt occupy one canonical append frame.
/// A torn pair is rejected without repair. AttemptHead still commits to the
/// 320-byte signed attempt, which commits to the exact witness envelope.
pub fn reconcile_archived_endorsement(dir:&Path,receipt:&Path,ledger:&Path,attempts:&Path,t:&ArchiveTrust<'_>,key:&VerifyingKey,root:&VerifyingKey,constitution:Hash,binding:&[u8],p:&RegistryWitnessPin,witness:&[u8],fixed:Hash,checkpoint:&[u8],endorsement:&[u8],signature:[u8;64])->io::Result<RegisteredObservation>{
 archived_interrupt_inner(dir,receipt,ledger,attempts,t,key,root,constitution,binding,p,witness,fixed,checkpoint,endorsement,signature,|_|Ok(()),|f,r|f.write_all(r))
}
fn archived_interrupt_inner(dir:&Path,receipt:&Path,ledger:&Path,attempts:&Path,t:&ArchiveTrust<'_>,key:&VerifyingKey,root:&VerifyingKey,constitution:Hash,binding:&[u8],p:&RegistryWitnessPin,witness:&[u8],fixed:Hash,checkpoint:&[u8],endorsement:&[u8],signature:[u8;64],stop:impl Fn(u8)->io::Result<()>,write:impl FnOnce(&mut File,&[u8])->io::Result<()>)->io::Result<RegisteredObservation>{
 verify_registry_witness(t,key,root,constitution,binding,p,witness,fixed)?;
 let b=verify_registry_binding(t,key,root,constitution,binding,p.binding)?;
 let mut af=open_evidence(attempts,true)?;af.try_lock().map_err(|_|bad())?;
 let limit=ARCHIVED_ATTEMPT_WIDTH*ATTEMPT_LIMIT;let mut ab=read_bounded(&mut af,limit)?;let mut consumed=None;
 let observation=reconcile_registered_inner(dir,receipt,ledger,t,key,root,constitution,&p.endorsement,checkpoint,endorsement,|s,prior,candidate,record|{
 attempt_attached(attempts,&af)?;if registry_objects(s,&af)?!=b.objects{return Err(bad())}
 let (ah,prev,pending)=replay_archived_attempts(t,key,root,constitution,&b,binding,p.binding,&ab,&s.bytes[5],prior)?;
 if pending||ah!=p.attempt||ah.count>=ATTEMPT_LIMIT as u64||p.epoch!=ah.count+1||p.predecessor!=prev{return Err(bad())}
 let pin=AttemptPin{prior:prior.clone(),candidate:candidate.clone(),record:hash(record)};
 let mut frame=witnessed_attempt_body(constitution,&ah,&pin,p.binding,fixed)?;
 root.verify_strict(&witnessed_attempt_message(&frame),&Signature::from_bytes(&signature)).map_err(|_|bad())?;
 frame.extend(signature);let next=AttemptHead{count:ah.count+1,tip:hash(&frame)};frame.extend(witness);
 if read_bounded(&mut af,limit)?!=ab{return Err(bad())}
 s.validate()?;stop(0)?;write(&mut af,&frame)?;stop(1)?;af.sync_all()?;stop(2)?;ab.extend(&frame);
 attempt_attached(attempts,&af)?;if read_bounded(&mut af,limit)?!=ab{return Err(bad())}
 consumed=Some(next);Ok(())
 },|stage|stop(stage+3),|f,r|f.write_all(r))?;
 attempt_attached(attempts,&af)?;if read_bounded(&mut af,limit)?!=ab{return Err(bad())}
 Ok(RegisteredObservation{attempt:consumed.ok_or_else(bad)?,observation})
}
pub fn inspect_archived_attempts(dir:&Path,receipt:&Path,ledger:&Path,attempts:&Path,t:&ArchiveTrust<'_>,key:&VerifyingKey,root:&VerifyingKey,constitution:Hash,binding:&[u8],p:&RegistryWitnessPin,witness:&[u8],fixed:Hash)->io::Result<bool>{
 verify_registry_witness(t,key,root,constitution,binding,p,witness,fixed)?;
 let b=verify_registry_binding(t,key,root,constitution,binding,p.binding)?;
 let mut af=open_evidence(attempts,false)?;af.try_lock_shared().map_err(|_|bad())?;
 let mut s=WitnessSnapshot::acquire(dir,receipt,ledger,false)?;
 let index=s.index(t,key,root,constitution)?;let eh=replay_inherited(t,key,root,constitution,&s.bytes[5],&index)?;
 let limit=ARCHIVED_ATTEMPT_WIDTH*ATTEMPT_LIMIT;let ab=read_bounded(&mut af,limit)?;
 let (ah,prev,pending)=replay_archived_attempts(t,key,root,constitution,&b,binding,p.binding,&ab,&s.bytes[5],&eh)?;
 if ah!=p.attempt||eh!=p.endorsement||registry_objects(&s,&af)?!=b.objects||p.epoch!=ah.count+1||p.predecessor!=prev{return Err(bad())}
 s.validate()?;attempt_attached(attempts,&af)?;if read_bounded(&mut af,limit)?!=ab{return Err(bad())}Ok(pending)
}


#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ArchiveInterruption{Absent,PartialAuthorization,PartialWitness,ConsumedPending,Retained,Conflicting}
#[derive(Debug)]
pub struct ArchiveInterruptionReport{pub disposition:ArchiveInterruption,pub observed_bytes:usize,pub observed_digest:Hash,pub candidate_bytes:usize}
/// Read-only reconciliation against a pre-retained exact candidate pair commitment.
/// No returned disposition authorizes repair or retry.
pub fn inspect_archived_interruption(dir:&Path,receipt:&Path,ledger:&Path,attempts:&Path,t:&ArchiveTrust<'_>,key:&VerifyingKey,root:&VerifyingKey,constitution:Hash,binding:&[u8],p:&RegistryWitnessPin,witness:&[u8],fixed:Hash,checkpoint:&[u8],endorsement:&[u8],signature:[u8;64],candidate_pin:Hash)->io::Result<ArchiveInterruptionReport>{
 verify_registry_witness(t,key,root,constitution,binding,p,witness,fixed)?;
 let b=verify_registry_binding(t,key,root,constitution,binding,p.binding)?;
 let ep=EndorsementPin{epoch:p.endorsement.epoch.checked_add(1).ok_or_else(bad)?,predecessor:p.endorsement.tip,checkpoint:hash(checkpoint)};
 let tip=verify_endorsement(t,key,root,constitution,&ep,checkpoint,endorsement)?;
 let candidate=EndorsementHead{epoch:ep.epoch,tip};
 let mut record=checkpoint.to_vec();record.extend(endorsement);
 let pin=AttemptPin{prior:p.endorsement.clone(),candidate:candidate.clone(),record:hash(&record)};
 let mut pair=witnessed_attempt_body(constitution,&p.attempt,&pin,p.binding,fixed)?;
 root.verify_strict(&witnessed_attempt_message(&pair),&Signature::from_bytes(&signature)).map_err(|_|bad())?;
 pair.extend(signature);pair.extend(witness);if hash(&pair)!=candidate_pin{return Err(bad())}
 let mut af=open_evidence(attempts,false)?;af.try_lock_shared().map_err(|_|bad())?;
 let mut s=WitnessSnapshot::acquire(dir,receipt,ledger,false)?;
 if registry_objects(&s,&af)?!=b.objects{return Err(bad())}
 let index=s.index(t,key,root,constitution)?;
 let cp=decode_restart_checkpoint(t,key,root,constitution,checkpoint,ep.checkpoint)?;checkpoint_matches(&index,&cp)?;
 let eh=replay_inherited(t,key,root,constitution,&s.bytes[5],&index)?;
 let limit=ARCHIVED_ATTEMPT_WIDTH*ATTEMPT_LIMIT;let ab=read_bounded(&mut af,limit)?;
 let boundary=p.attempt.count as usize*ARCHIVED_ATTEMPT_WIDTH;
 if ab.len()<boundary{return Err(bad())}
 let prior_end=p.endorsement.epoch as usize*ENDORSEMENT_RECORD_WIDTH;
 let prior_bytes=s.bytes[5].get(..prior_end).ok_or_else(bad)?;
 let prior_head=replay_inherited(t,key,root,constitution,prior_bytes,&index)?;
 if prior_head!=p.endorsement{return Err(bad())}
 if let Some(last)=prior_bytes.chunks_exact(ENDORSEMENT_RECORD_WIDTH).last(){let raw=&last[..CHECKPOINT_WIDTH];let old=decode_restart_checkpoint(t,key,root,constitution,raw,hash(raw))?;monotonic_checkpoint(&old,&cp)?;}
 let (ah,prev,pending)=replay_archived_attempts(t,key,root,constitution,&b,binding,p.binding,&ab[..boundary],prior_bytes,&prior_head)?;
 if pending||ah!=p.attempt||p.epoch!=ah.count+1||p.predecessor!=prev{return Err(bad())}
 let tail=&ab[boundary..];
 let disposition=if !pair.starts_with(tail){ArchiveInterruption::Conflicting}
 else if tail.len()<ARCHIVED_ATTEMPT_WIDTH&&eh!=prior_head{ArchiveInterruption::Conflicting}
 else if tail.is_empty(){ArchiveInterruption::Absent}
 else if tail.len()<WITNESSED_ATTEMPT_WIDTH{ArchiveInterruption::PartialAuthorization}
 else if tail.len()<ARCHIVED_ATTEMPT_WIDTH{ArchiveInterruption::PartialWitness}
 else if eh==prior_head{ArchiveInterruption::ConsumedPending}
 else if eh==candidate&&s.bytes[5].get(prior_end..)==Some(record.as_slice()){ArchiveInterruption::Retained}
 else{ArchiveInterruption::Conflicting};
 s.validate()?;attempt_attached(attempts,&af)?;if read_bounded(&mut af,limit)?!=ab{return Err(bad())}
 Ok(ArchiveInterruptionReport{disposition,observed_bytes:ab.len(),observed_digest:hash(&ab),candidate_bytes:tail.len()})
}


pub const INTERRUPTION_RECEIPT_WIDTH:usize=289;
/// A signed observation, not authority to recover or repeat an attempt.
pub struct InterruptionReceipt{pub binding:Hash,pub witness:Hash,pub candidate:Hash,pub prior:AttemptHead,pub report:ArchiveInterruptionReport}
fn interruption_body(constitution:Hash,r:&InterruptionReceipt)->io::Result<Vec<u8>>{
 if [constitution,r.binding,r.witness,r.candidate].contains(&[0;32])||r.prior.count>=ATTEMPT_LIMIT as u64||(r.prior.count==0)!=(r.prior.tip==[0;32])||r.report.observed_bytes>ARCHIVED_ATTEMPT_WIDTH*ATTEMPT_LIMIT||r.report.observed_bytes!=r.prior.count as usize*ARCHIVED_ATTEMPT_WIDTH+r.report.candidate_bytes{return Err(bad())}
 let n=r.report.candidate_bytes;
 let code=match r.report.disposition{ArchiveInterruption::Absent if n==0=>0,ArchiveInterruption::PartialAuthorization if n>0&&n<320=>1,ArchiveInterruption::PartialWitness if (320..704).contains(&n)=>2,ArchiveInterruption::ConsumedPending if n==704=>3,ArchiveInterruption::Retained if n==704=>4,ArchiveInterruption::Conflicting=>5,_=>return Err(bad())};
 let mut b=b"QZIR\0\x01\0\0".to_vec();b.extend(constitution);b.extend(r.binding);b.extend(r.witness);b.extend(r.candidate);b.extend(r.prior.count.to_be_bytes());b.extend(r.prior.tip);b.push(code);b.extend((r.report.observed_bytes as u64).to_be_bytes());b.extend((n as u64).to_be_bytes());b.extend(r.report.observed_digest);Ok(b)
}
fn interruption_message(b:&[u8])->Vec<u8>{let mut m=b"QUARTZ/G245/INTERRUPTION\0".to_vec();m.extend(b);m}
pub fn interruption_signing_message(constitution:Hash,r:&InterruptionReceipt)->io::Result<Vec<u8>>{Ok(interruption_message(&interruption_body(constitution,r)?))}
pub fn assemble_interruption_receipt(t:&ArchiveTrust<'_>,constitution:Hash,r:&InterruptionReceipt,signature:[u8;64])->io::Result<Vec<u8>>{
 let mut b=interruption_body(constitution,r)?;
 t.observer.verify_strict(&interruption_message(&b),&Signature::from_bytes(&signature)).map_err(|_|bad())?;b.extend(signature);Ok(b)
}
pub fn verify_interruption_receipt(t:&ArchiveTrust<'_>,constitution:Hash,r:&InterruptionReceipt,raw:&[u8],fixed:Hash)->io::Result<Hash>{
 if raw.len()!=INTERRUPTION_RECEIPT_WIDTH||hash(raw)!=fixed{return Err(bad())}
 if assemble_interruption_receipt(t,constitution,r,raw[225..].try_into().unwrap())?.as_slice()!=raw{return Err(bad())}Ok(fixed)
}
/// Acquire a fresh read-only observation and obtain its observer signature.
pub fn observe_signed_interruption(dir:&Path,receipt:&Path,ledger:&Path,attempts:&Path,t:&ArchiveTrust<'_>,key:&VerifyingKey,root:&VerifyingKey,constitution:Hash,binding:&[u8],p:&RegistryWitnessPin,witness:&[u8],fixed:Hash,checkpoint:&[u8],endorsement:&[u8],signature:[u8;64],candidate_pin:Hash,sign:impl FnOnce(&[u8])->[u8;64])->io::Result<(InterruptionReceipt,Vec<u8>)>{
 let report=inspect_archived_interruption(dir,receipt,ledger,attempts,t,key,root,constitution,binding,p,witness,fixed,checkpoint,endorsement,signature,candidate_pin)?;
 let r=InterruptionReceipt{binding:p.binding,witness:fixed,candidate:candidate_pin,prior:p.attempt.clone(),report};
 let sig=sign(&interruption_signing_message(constitution,&r)?);let raw=assemble_interruption_receipt(t,constitution,&r,sig)?;Ok((r,raw))
}


pub const OBSERVATION_CHAIN_WIDTH:usize=433;
pub const OBSERVATION_CHAIN_LIMIT:usize=8192;
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct ObservationHead{pub count:u64,pub tip:Hash}
fn decode_interruption(t:&ArchiveTrust<'_>,constitution:Hash,raw:&[u8])->io::Result<InterruptionReceipt>{
 if raw.len()!=INTERRUPTION_RECEIPT_WIDTH{return Err(bad())}
 let disposition=match raw[176]{0=>ArchiveInterruption::Absent,1=>ArchiveInterruption::PartialAuthorization,2=>ArchiveInterruption::PartialWitness,3=>ArchiveInterruption::ConsumedPending,4=>ArchiveInterruption::Retained,5=>ArchiveInterruption::Conflicting,_=>return Err(bad())};
 let r=InterruptionReceipt{binding:raw[40..72].try_into().unwrap(),witness:raw[72..104].try_into().unwrap(),candidate:raw[104..136].try_into().unwrap(),prior:AttemptHead{count:u64::from_be_bytes(raw[136..144].try_into().unwrap()),tip:raw[144..176].try_into().unwrap()},report:ArchiveInterruptionReport{disposition,observed_bytes:usize::try_from(u64::from_be_bytes(raw[177..185].try_into().unwrap())).map_err(|_|bad())?,candidate_bytes:usize::try_from(u64::from_be_bytes(raw[185..193].try_into().unwrap())).map_err(|_|bad())?,observed_digest:raw[193..225].try_into().unwrap()}};
 verify_interruption_receipt(t,constitution,&r,raw,hash(raw))?;Ok(r)
}
fn observation_chain_body(constitution:Hash,head:&ObservationHead,receipt:&[u8])->io::Result<Vec<u8>>{
 if constitution==[0;32]||head.count>=OBSERVATION_CHAIN_LIMIT as u64||(head.count==0)!=(head.tip==[0;32])||receipt.len()!=INTERRUPTION_RECEIPT_WIDTH{return Err(bad())}
 let mut b=b"QZOC\0\x01\0\0".to_vec();b.extend(constitution);b.extend((head.count+1).to_be_bytes());b.extend(head.tip);b.extend(receipt);Ok(b)
}
fn observation_chain_message(b:&[u8])->Vec<u8>{let mut m=b"QUARTZ/G246/OBSERVATION-CHAIN\0".to_vec();m.extend(b);m}
pub fn observation_chain_signing_message(t:&ArchiveTrust<'_>,constitution:Hash,binding:Hash,head:&ObservationHead,receipt:&[u8])->io::Result<Vec<u8>>{
 if binding==[0;32]||decode_interruption(t,constitution,receipt)?.binding!=binding{return Err(bad())}
 Ok(observation_chain_message(&observation_chain_body(constitution,head,receipt)?))
}
fn replay_observation_chain(t:&ArchiveTrust<'_>,constitution:Hash,binding:Hash,raw:&[u8])->io::Result<ObservationHead>{
 if constitution==[0;32]||binding==[0;32]||raw.len()>OBSERVATION_CHAIN_WIDTH*OBSERVATION_CHAIN_LIMIT||raw.len()%OBSERVATION_CHAIN_WIDTH!=0{return Err(bad())}
 let mut head=ObservationHead{count:0,tip:[0;32]};
 for frame in raw.chunks_exact(OBSERVATION_CHAIN_WIDTH){
 let receipt=&frame[80..369];
 let msg=observation_chain_signing_message(t,constitution,binding,&head,receipt)?;
 if observation_chain_body(constitution,&head,receipt)?.as_slice()!=&frame[..369]{return Err(bad())}
 t.observer.verify_strict(&msg,&Signature::from_bytes(&frame[369..].try_into().unwrap())).map_err(|_|bad())?;
 head=ObservationHead{count:head.count+1,tip:hash(frame)};
 }Ok(head)
}
/// A caller-retained expected head is required; this is observation history only.
pub fn inspect_observation_chain(path:&Path,t:&ArchiveTrust<'_>,constitution:Hash,binding:Hash,expected:&ObservationHead)->io::Result<ObservationHead>{
 let mut f=open_evidence(path,false)?;f.try_lock_shared().map_err(|_|bad())?;
 let limit=OBSERVATION_CHAIN_WIDTH*OBSERVATION_CHAIN_LIMIT;let b=read_bounded(&mut f,limit)?;
 let head=replay_observation_chain(t,constitution,binding,&b)?;
 if &head!=expected||read_bounded(&mut f,limit)?!=b{return Err(bad())}attempt_attached(path,&f)?;Ok(head)
}
/// Precreated separate receipt ledger. Errors after write may leave persistent bytes.
pub fn retain_observation_receipt(path:&Path,t:&ArchiveTrust<'_>,constitution:Hash,binding:Hash,expected:&ObservationHead,receipt:&[u8],signature:[u8;64])->io::Result<ObservationHead>{
 let mut f=open_evidence(path,true)?;f.try_lock().map_err(|_|bad())?;
 let limit=OBSERVATION_CHAIN_WIDTH*OBSERVATION_CHAIN_LIMIT;let mut b=read_bounded(&mut f,limit)?;
 let head=replay_observation_chain(t,constitution,binding,&b)?;
 if &head!=expected{return Err(bad())}
 let msg=observation_chain_signing_message(t,constitution,binding,&head,receipt)?;
 t.observer.verify_strict(&msg,&Signature::from_bytes(&signature)).map_err(|_|bad())?;
 let mut frame=observation_chain_body(constitution,&head,receipt)?;frame.extend(signature);
 attempt_attached(path,&f)?;if read_bounded(&mut f,limit)?!=b{return Err(bad())}
 f.write_all(&frame)?;f.sync_all()?;b.extend(&frame);
 attempt_attached(path,&f)?;if read_bounded(&mut f,limit)?!=b{return Err(bad())}
 Ok(ObservationHead{count:head.count+1,tip:hash(&frame)})
}


pub const OBSERVATION_FINALITY_WIDTH:usize=376;
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct ObservationFinality{pub binding:Hash,pub registry_witness:Hash,pub observation:ObservationHead,pub epoch:u64,pub predecessor:Hash}
fn observation_finality_body(constitution:Hash,p:&ObservationFinality)->io::Result<Vec<u8>>{
 if [constitution,p.binding,p.registry_witness].contains(&[0;32])||p.epoch==0||(p.epoch==1)!=(p.predecessor==[0;32])||p.observation.count>OBSERVATION_CHAIN_LIMIT as u64||(p.observation.count==0)!=(p.observation.tip==[0;32]){return Err(bad())}
 let mut b=b"QZOF\0\x01\0\0".to_vec();b.extend(constitution);b.extend(p.binding);b.extend(p.registry_witness);b.extend(p.observation.count.to_be_bytes());b.extend(p.observation.tip);b.extend(p.epoch.to_be_bytes());b.extend(p.predecessor);Ok(b)
}
pub fn observation_finality_messages(t:&ArchiveTrust<'_>,constitution:Hash,p:&ObservationFinality)->io::Result<[Vec<u8>;3]>{
 let w=&t.trust.witnesses;if w.iter().enumerate().any(|(i,k)|k.is_weak()||w[..i].contains(k)){return Err(bad())}
 let b=observation_finality_body(constitution,p)?;
 Ok(std::array::from_fn(|i|{let mut m=b"QUARTZ/G247/OBSERVATION-FINALITY\0".to_vec();m.push(i as u8);for k in w{m.extend(k.as_bytes());}m.extend(&b);m}))
}
pub fn assemble_observation_finality(t:&ArchiveTrust<'_>,constitution:Hash,p:&ObservationFinality,sigs:[[u8;64];3])->io::Result<Vec<u8>>{
 let m=observation_finality_messages(t,constitution,p)?;let mut b=observation_finality_body(constitution,p)?;
 for i in 0..3{t.trust.witnesses[i].verify_strict(&m[i],&Signature::from_bytes(&sigs[i])).map_err(|_|bad())?;b.extend(sigs[i]);}Ok(b)
}
pub fn verify_observation_finality(t:&ArchiveTrust<'_>,constitution:Hash,p:&ObservationFinality,raw:&[u8],fixed:Hash)->io::Result<Hash>{
 if raw.len()!=OBSERVATION_FINALITY_WIDTH||hash(raw)!=fixed{return Err(bad())}
 let sigs=std::array::from_fn(|i|raw[184+i*64..248+i*64].try_into().unwrap());
 if assemble_observation_finality(t,constitution,p,sigs)?.as_slice()!=raw{return Err(bad())}Ok(fixed)
}
/// Read-only simultaneous acquisition of eight evidence files. A signed
/// finality checkpoint authenticates observed history, not recovery authority.
pub fn inspect_finalized_observations(dir:&Path,receipt:&Path,ledger:&Path,attempts:&Path,observations:&Path,t:&ArchiveTrust<'_>,key:&VerifyingKey,root:&VerifyingKey,constitution:Hash,binding:&[u8],wp:&RegistryWitnessPin,witness:&[u8],p:&ObservationFinality,raw:&[u8],fixed:Hash)->io::Result<bool>{
 verify_observation_finality(t,constitution,p,raw,fixed)?;
 if p.binding!=wp.binding{return Err(bad())}
 verify_registry_witness(t,key,root,constitution,binding,wp,witness,p.registry_witness)?;
 let b=verify_registry_binding(t,key,root,constitution,binding,p.binding)?;
 let mut of=open_evidence(observations,false)?;of.try_lock_shared().map_err(|_|bad())?;
 let mut af=open_evidence(attempts,false)?;af.try_lock_shared().map_err(|_|bad())?;
 let mut s=WitnessSnapshot::acquire(dir,receipt,ledger,false)?;
 let om=of.metadata()?;if Identity::same(&om,&af.metadata()?){return Err(bad())}for f in &s.files{if Identity::same(&om,&f.metadata()?){return Err(bad())}}
 let index=s.index(t,key,root,constitution)?;let eh=replay_inherited(t,key,root,constitution,&s.bytes[5],&index)?;
 let al=ARCHIVED_ATTEMPT_WIDTH*ATTEMPT_LIMIT;let ab=read_bounded(&mut af,al)?;
 let (ah,prev,pending)=replay_archived_attempts(t,key,root,constitution,&b,binding,p.binding,&ab,&s.bytes[5],&eh)?;
 if ah!=wp.attempt||eh!=wp.endorsement||registry_objects(&s,&af)?!=b.objects||wp.epoch!=ah.count+1||wp.predecessor!=prev{return Err(bad())}
 let ol=OBSERVATION_CHAIN_WIDTH*OBSERVATION_CHAIN_LIMIT;let ob=read_bounded(&mut of,ol)?;
 if replay_observation_chain(t,constitution,p.binding,&ob)?!=p.observation{return Err(bad())}
 s.validate()?;attempt_attached(attempts,&af)?;attempt_attached(observations,&of)?;
 if read_bounded(&mut af,al)?!=ab||read_bounded(&mut of,ol)?!=ob{return Err(bad())}Ok(pending)
}


pub const FINALITY_SUCCESSION_WIDTH:usize=OBSERVATION_FINALITY_WIDTH+REGISTRY_WITNESS_WIDTH;
pub const FINALITY_SUCCESSION_LIMIT:usize=8192;
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct FinalityHead{pub count:u64,pub tip:Hash}
fn decode_finality(t:&ArchiveTrust<'_>,constitution:Hash,raw:&[u8])->io::Result<ObservationFinality>{
 if raw.len()!=OBSERVATION_FINALITY_WIDTH{return Err(bad())}
 let p=ObservationFinality{binding:raw[40..72].try_into().unwrap(),registry_witness:raw[72..104].try_into().unwrap(),observation:ObservationHead{count:u64::from_be_bytes(raw[104..112].try_into().unwrap()),tip:raw[112..144].try_into().unwrap()},epoch:u64::from_be_bytes(raw[144..152].try_into().unwrap()),predecessor:raw[152..184].try_into().unwrap()};
 verify_observation_finality(t,constitution,&p,raw,hash(raw))?;Ok(p)
}
fn decode_registry_witness_pin(raw:&[u8])->io::Result<RegistryWitnessPin>{
 if raw.len()!=REGISTRY_WITNESS_WIDTH{return Err(bad())}
 Ok(RegistryWitnessPin{binding:raw[40..72].try_into().unwrap(),attempt:AttemptHead{count:u64::from_be_bytes(raw[72..80].try_into().unwrap()),tip:raw[80..112].try_into().unwrap()},endorsement:EndorsementHead{epoch:u64::from_be_bytes(raw[112..120].try_into().unwrap()),tip:raw[120..152].try_into().unwrap()},epoch:u64::from_be_bytes(raw[152..160].try_into().unwrap()),predecessor:raw[160..192].try_into().unwrap()})
}
/// Exact prefix verification against a fully authenticated current inventory.
/// The prefix tip is the digest of the original canonical record, not an
/// attacker-supplied count or a newly signed replacement.
fn prefix_tip(bytes:&[u8],count:u64,width:usize,component:std::ops::Range<usize>)->io::Result<Hash>{
 if count==0{return Ok([0;32])}
 let end=usize::try_from(count).map_err(|_|bad())?.checked_mul(width).ok_or_else(bad)?;
 let rec=bytes.get(end-width..end).ok_or_else(bad)?;
 Ok(hash(rec.get(component).ok_or_else(bad)?))
}
fn replay_finality_succession(t:&ArchiveTrust<'_>,key:&VerifyingKey,root:&VerifyingKey,constitution:Hash,binding:&[u8],binding_pin:Hash,raw:&[u8],genesis_pin:Hash,ab:&[u8],eb:&[u8],ob:&[u8])->io::Result<(FinalityHead,Option<(ObservationFinality,RegistryWitnessPin)>)>{
 if genesis_pin==[0;32]||raw.len()>FINALITY_SUCCESSION_WIDTH*FINALITY_SUCCESSION_LIMIT||raw.len()%FINALITY_SUCCESSION_WIDTH!=0{return Err(bad())}
 let registry=verify_registry_binding(t,key,root,constitution,binding,binding_pin)?;
 let mut head=FinalityHead{count:0,tip:[0;32]};let mut last:Option<(ObservationFinality,RegistryWitnessPin)>=None;
 for frame in raw.chunks_exact(FINALITY_SUCCESSION_WIDTH){
 let fr=&frame[..OBSERVATION_FINALITY_WIDTH];let wr=&frame[OBSERVATION_FINALITY_WIDTH..];
 let p=decode_finality(t,constitution,fr)?;let wp=decode_registry_witness_pin(wr)?;
 if p.binding!=binding_pin||wp.binding!=binding_pin||p.epoch!=head.count+1||p.predecessor!=head.tip{return Err(bad())}
 if head.count==0&&hash(frame)!=genesis_pin{return Err(bad())}
 verify_registry_witness(t,key,root,constitution,binding,&wp,wr,p.registry_witness)?;
 if wp.epoch!=wp.attempt.count.checked_add(1).ok_or_else(bad)?{return Err(bad())}
 if prefix_tip(ab,wp.attempt.count,ARCHIVED_ATTEMPT_WIDTH,0..WITNESSED_ATTEMPT_WIDTH)?!=wp.attempt.tip||
 prefix_tip(ab,wp.attempt.count,ARCHIVED_ATTEMPT_WIDTH,WITNESSED_ATTEMPT_WIDTH..ARCHIVED_ATTEMPT_WIDTH)?!=wp.predecessor||
 prefix_tip(eb,wp.endorsement.epoch,ENDORSEMENT_RECORD_WIDTH,CHECKPOINT_WIDTH..ENDORSEMENT_RECORD_WIDTH)?!=wp.endorsement.tip||
 prefix_tip(ob,p.observation.count,OBSERVATION_CHAIN_WIDTH,0..OBSERVATION_CHAIN_WIDTH)?!=p.observation.tip{return Err(bad())}
 // A historical checkpoint can show either a retained successor or exactly
 // one pending attempt. Its endorsement count cannot precede enrollment.
 let completed=wp.endorsement.epoch.checked_sub(registry.initial_endorsement.epoch).ok_or_else(bad)?;
 if completed>wp.attempt.count||wp.attempt.count-completed>1{return Err(bad())}
 if let Some((old,ow))=&last{
 if p.observation.count<old.observation.count||wp.attempt.count<ow.attempt.count||wp.endorsement.epoch<ow.endorsement.epoch{return Err(bad())}
 // No finality-only churn: require at least one actual highwater advance.
 if p.observation.count==old.observation.count&&wp.attempt.count==ow.attempt.count&&wp.endorsement.epoch==ow.endorsement.epoch{return Err(bad())}
 }
 head=FinalityHead{count:head.count+1,tip:hash(frame)};last=Some((p,wp));
 }Ok((head,last))
}
/// One retained acquisition across nine evidence files. Mutation is limited
/// to the finality ledger; no repair or rollback is performed.
fn finality_succession_inner(dir:&Path,receipt:&Path,ledger:&Path,attempts:&Path,observations:&Path,finality:&Path,t:&ArchiveTrust<'_>,key:&VerifyingKey,root:&VerifyingKey,constitution:Hash,binding:&[u8],binding_pin:Hash,genesis_pin:Hash,expected:&FinalityHead,candidate:Option<&[u8]>)->io::Result<FinalityHead>{
 finality_succession_hook(dir,receipt,ledger,attempts,observations,finality,t,key,root,constitution,binding,binding_pin,genesis_pin,expected,candidate,|_|Ok(()),|f,r|f.write_all(r))
}
fn finality_succession_hook(dir:&Path,receipt:&Path,ledger:&Path,attempts:&Path,observations:&Path,finality:&Path,t:&ArchiveTrust<'_>,key:&VerifyingKey,root:&VerifyingKey,constitution:Hash,binding:&[u8],binding_pin:Hash,genesis_pin:Hash,expected:&FinalityHead,candidate:Option<&[u8]>,stop:impl Fn(u8)->io::Result<()>,write:impl FnOnce(&mut File,&[u8])->io::Result<()>)->io::Result<FinalityHead>{
 let b=verify_registry_binding(t,key,root,constitution,binding,binding_pin)?;
 let mut ff=open_evidence(finality,candidate.is_some())?;
 if candidate.is_some(){ff.try_lock().map_err(|_|bad())?;}else{ff.try_lock_shared().map_err(|_|bad())?;}
 let mut of=open_evidence(observations,false)?;of.try_lock_shared().map_err(|_|bad())?;
 let mut af=open_evidence(attempts,false)?;af.try_lock_shared().map_err(|_|bad())?;
 let mut s=WitnessSnapshot::acquire(dir,receipt,ledger,false)?;
 let fm=ff.metadata()?;let om=of.metadata()?;let am=af.metadata()?;
 if Identity::same(&fm,&om)||Identity::same(&fm,&am)||Identity::same(&om,&am){return Err(bad())}
 for f in &s.files{let m=f.metadata()?;if Identity::same(&fm,&m)||Identity::same(&om,&m){return Err(bad())}}
 if registry_objects(&s,&af)?!=b.objects{return Err(bad())}
 let index=s.index(t,key,root,constitution)?;let eh=replay_inherited(t,key,root,constitution,&s.bytes[5],&index)?;
 let al=ARCHIVED_ATTEMPT_WIDTH*ATTEMPT_LIMIT;let ab=read_bounded(&mut af,al)?;
 let (ah,prev,_pending)=replay_archived_attempts(t,key,root,constitution,&b,binding,binding_pin,&ab,&s.bytes[5],&eh)?;
 let ol=OBSERVATION_CHAIN_WIDTH*OBSERVATION_CHAIN_LIMIT;let ob=read_bounded(&mut of,ol)?;
 let oh=replay_observation_chain(t,constitution,binding_pin,&ob)?;
 let fl=FINALITY_SUCCESSION_WIDTH*FINALITY_SUCCESSION_LIMIT;let mut fb=read_bounded(&mut ff,fl)?;
 let (head,_)=replay_finality_succession(t,key,root,constitution,binding,binding_pin,&fb,genesis_pin,&ab,&s.bytes[5],&ob)?;
 if &head!=expected{return Err(bad())}
 let mut next=head;
 if let Some(frame)=candidate{
 if frame.len()!=FINALITY_SUCCESSION_WIDTH||next.count>=FINALITY_SUCCESSION_LIMIT as u64{return Err(bad())}
 let mut proposed=fb.clone();proposed.extend(frame);
 let (h,last)=replay_finality_succession(t,key,root,constitution,binding,binding_pin,&proposed,genesis_pin,&ab,&s.bytes[5],&ob)?;
 let (p,wp)=last.ok_or_else(bad)?;
 if p.observation!=oh||wp.attempt!=ah||wp.endorsement!=eh||wp.predecessor!=prev{return Err(bad())}
 s.validate()?;attempt_attached(attempts,&af)?;attempt_attached(observations,&of)?;attempt_attached(finality,&ff)?;
 if read_bounded(&mut af,al)?!=ab||read_bounded(&mut of,ol)?!=ob||read_bounded(&mut ff,fl)?!=fb{return Err(bad())}
 stop(0)?;write(&mut ff,frame)?;stop(1)?;ff.sync_all()?;stop(2)?;fb=proposed;next=h;
 }
 s.validate()?;attempt_attached(attempts,&af)?;attempt_attached(observations,&of)?;attempt_attached(finality,&ff)?;
 if read_bounded(&mut af,al)?!=ab||read_bounded(&mut of,ol)?!=ob||read_bounded(&mut ff,fl)?!=fb{return Err(bad())}Ok(next)
}
pub fn inspect_finality_succession(dir:&Path,receipt:&Path,ledger:&Path,attempts:&Path,observations:&Path,finality:&Path,t:&ArchiveTrust<'_>,key:&VerifyingKey,root:&VerifyingKey,constitution:Hash,binding:&[u8],binding_pin:Hash,genesis_pin:Hash,expected:&FinalityHead)->io::Result<FinalityHead>{
 finality_succession_inner(dir,receipt,ledger,attempts,observations,finality,t,key,root,constitution,binding,binding_pin,genesis_pin,expected,None)
}
pub fn retain_finality_successor(dir:&Path,receipt:&Path,ledger:&Path,attempts:&Path,observations:&Path,finality:&Path,t:&ArchiveTrust<'_>,key:&VerifyingKey,root:&VerifyingKey,constitution:Hash,binding:&[u8],binding_pin:Hash,genesis_pin:Hash,expected:&FinalityHead,frame:&[u8])->io::Result<FinalityHead>{
 finality_succession_inner(dir,receipt,ledger,attempts,observations,finality,t,key,root,constitution,binding,binding_pin,genesis_pin,expected,Some(frame))
}


#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum FinalityInterruption{Absent,PartialFinality,PartialRegistryWitness,CompleteObserved,Conflicting}
#[derive(Debug)]
pub struct FinalityInterruptionReport{pub disposition:FinalityInterruption,pub observed_bytes:usize,pub observed_digest:Hash,pub candidate_bytes:usize}
/// Read-only observation against a fixed, pre-retained candidate digest.
/// CompleteObserved does not claim synchronization or independent custody.
pub fn inspect_finality_interruption(dir:&Path,receipt:&Path,ledger:&Path,attempts:&Path,observations:&Path,finality:&Path,t:&ArchiveTrust<'_>,key:&VerifyingKey,root:&VerifyingKey,constitution:Hash,binding:&[u8],binding_pin:Hash,genesis_pin:Hash,expected:&FinalityHead,candidate:&[u8],candidate_pin:Hash)->io::Result<FinalityInterruptionReport>{
 if candidate.len()!=FINALITY_SUCCESSION_WIDTH||hash(candidate)!=candidate_pin||expected.count>=FINALITY_SUCCESSION_LIMIT as u64{return Err(bad())}
 let b=verify_registry_binding(t,key,root,constitution,binding,binding_pin)?;
 let mut ff=open_evidence(finality,false)?;ff.try_lock_shared().map_err(|_|bad())?;
 let mut of=open_evidence(observations,false)?;of.try_lock_shared().map_err(|_|bad())?;
 let mut af=open_evidence(attempts,false)?;af.try_lock_shared().map_err(|_|bad())?;
 let mut s=WitnessSnapshot::acquire(dir,receipt,ledger,false)?;
 let fm=ff.metadata()?;let om=of.metadata()?;let am=af.metadata()?;
 if Identity::same(&fm,&om)||Identity::same(&fm,&am)||Identity::same(&om,&am){return Err(bad())}
 for f in &s.files{let m=f.metadata()?;if Identity::same(&fm,&m)||Identity::same(&om,&m){return Err(bad())}}
 if registry_objects(&s,&af)?!=b.objects{return Err(bad())}
 let index=s.index(t,key,root,constitution)?;let eh=replay_inherited(t,key,root,constitution,&s.bytes[5],&index)?;
 let al=ARCHIVED_ATTEMPT_WIDTH*ATTEMPT_LIMIT;let ab=read_bounded(&mut af,al)?;
 let (ah,prev,_)=replay_archived_attempts(t,key,root,constitution,&b,binding,binding_pin,&ab,&s.bytes[5],&eh)?;
 let ol=OBSERVATION_CHAIN_WIDTH*OBSERVATION_CHAIN_LIMIT;let ob=read_bounded(&mut of,ol)?;
 let oh=replay_observation_chain(t,constitution,binding_pin,&ob)?;
 let fl=FINALITY_SUCCESSION_WIDTH*FINALITY_SUCCESSION_LIMIT;let fb=read_bounded(&mut ff,fl)?;
 let boundary=expected.count as usize*FINALITY_SUCCESSION_WIDTH;
 let base=fb.get(..boundary).ok_or_else(bad)?;
 let (head,_)=replay_finality_succession(t,key,root,constitution,binding,binding_pin,base,genesis_pin,&ab,&s.bytes[5],&ob)?;
 if &head!=expected{return Err(bad())}
 let mut proposed=base.to_vec();proposed.extend(candidate);
 let (_,last)=replay_finality_succession(t,key,root,constitution,binding,binding_pin,&proposed,genesis_pin,&ab,&s.bytes[5],&ob)?;
 let (p,wp)=last.ok_or_else(bad)?;
 if p.observation!=oh||wp.attempt!=ah||wp.endorsement!=eh||wp.predecessor!=prev{return Err(bad())}
 let tail=&fb[boundary..];let n=tail.len();
 let disposition=if !candidate.starts_with(tail){FinalityInterruption::Conflicting}else if n==0{FinalityInterruption::Absent}else if n<OBSERVATION_FINALITY_WIDTH{FinalityInterruption::PartialFinality}else if n<FINALITY_SUCCESSION_WIDTH{FinalityInterruption::PartialRegistryWitness}else{FinalityInterruption::CompleteObserved};
 s.validate()?;attempt_attached(attempts,&af)?;attempt_attached(observations,&of)?;attempt_attached(finality,&ff)?;
 if read_bounded(&mut af,al)?!=ab||read_bounded(&mut of,ol)?!=ob||read_bounded(&mut ff,fl)?!=fb{return Err(bad())}
 Ok(FinalityInterruptionReport{disposition,observed_bytes:fb.len(),observed_digest:hash(&fb),candidate_bytes:n})
}


pub const FINALITY_INTERRUPTION_RECEIPT_WIDTH:usize=289;
/// Authenticated observation of finality evidence, never recovery authority.
pub struct FinalityInterruptionReceipt{pub binding:Hash,pub genesis:Hash,pub candidate:Hash,pub prior:FinalityHead,pub report:FinalityInterruptionReport}
fn finality_interruption_body(constitution:Hash,r:&FinalityInterruptionReceipt)->io::Result<Vec<u8>>{
 if [constitution,r.binding,r.genesis,r.candidate].contains(&[0;32])||r.prior.count>=FINALITY_SUCCESSION_LIMIT as u64||(r.prior.count==0)!=(r.prior.tip==[0;32])||r.report.observed_bytes>FINALITY_SUCCESSION_WIDTH*FINALITY_SUCCESSION_LIMIT||r.report.observed_bytes!= (r.prior.count as usize*FINALITY_SUCCESSION_WIDTH).checked_add(r.report.candidate_bytes).ok_or_else(bad)?{return Err(bad())}
 let n=r.report.candidate_bytes;
 let code=match r.report.disposition{FinalityInterruption::Absent if n==0=>0,FinalityInterruption::PartialFinality if n>0&&n<OBSERVATION_FINALITY_WIDTH=>1,FinalityInterruption::PartialRegistryWitness if (OBSERVATION_FINALITY_WIDTH..FINALITY_SUCCESSION_WIDTH).contains(&n)=>2,FinalityInterruption::CompleteObserved if n==FINALITY_SUCCESSION_WIDTH=>3,FinalityInterruption::Conflicting if n>0=>4,_=>return Err(bad())};
 let mut b=b"QZFI\0\x01\0\0".to_vec();b.extend(constitution);b.extend(r.binding);b.extend(r.genesis);b.extend(r.candidate);b.extend(r.prior.count.to_be_bytes());b.extend(r.prior.tip);b.push(code);b.extend((r.report.observed_bytes as u64).to_be_bytes());b.extend((n as u64).to_be_bytes());b.extend(r.report.observed_digest);Ok(b)
}
fn finality_interruption_message(body:&[u8])->Vec<u8>{let mut m=b"QUARTZ/G251/FINALITY-INTERRUPTION\0".to_vec();m.extend(body);m}
pub fn finality_interruption_signing_message(constitution:Hash,r:&FinalityInterruptionReceipt)->io::Result<Vec<u8>>{Ok(finality_interruption_message(&finality_interruption_body(constitution,r)?))}
pub fn assemble_finality_interruption_receipt(t:&ArchiveTrust<'_>,constitution:Hash,r:&FinalityInterruptionReceipt,sig:[u8;64])->io::Result<Vec<u8>>{
 let mut b=finality_interruption_body(constitution,r)?;
 t.observer.verify_strict(&finality_interruption_message(&b),&Signature::from_bytes(&sig)).map_err(|_|bad())?;b.extend(sig);Ok(b)
}
pub fn verify_finality_interruption_receipt(t:&ArchiveTrust<'_>,constitution:Hash,r:&FinalityInterruptionReceipt,raw:&[u8],fixed:Hash)->io::Result<Hash>{
 if raw.len()!=FINALITY_INTERRUPTION_RECEIPT_WIDTH||hash(raw)!=fixed{return Err(bad())}
 if assemble_finality_interruption_receipt(t,constitution,r,raw[225..].try_into().unwrap())?.as_slice()!=raw{return Err(bad())}Ok(fixed)
}
pub fn observe_signed_finality_interruption(dir:&Path,receipt:&Path,ledger:&Path,attempts:&Path,observations:&Path,finality:&Path,t:&ArchiveTrust<'_>,key:&VerifyingKey,root:&VerifyingKey,constitution:Hash,binding:&[u8],binding_pin:Hash,genesis_pin:Hash,expected:&FinalityHead,candidate:&[u8],candidate_pin:Hash,sign:impl FnOnce(&[u8])->[u8;64])->io::Result<(FinalityInterruptionReceipt,Vec<u8>)>{
 let report=inspect_finality_interruption(dir,receipt,ledger,attempts,observations,finality,t,key,root,constitution,binding,binding_pin,genesis_pin,expected,candidate,candidate_pin)?;
 let r=FinalityInterruptionReceipt{binding:binding_pin,genesis:genesis_pin,candidate:candidate_pin,prior:expected.clone(),report};
 let sig=sign(&finality_interruption_signing_message(constitution,&r)?);let raw=assemble_finality_interruption_receipt(t,constitution,&r,sig)?;Ok((r,raw))
}


pub const RAW_EVIDENCE_LIMIT:usize=64*1024*1024;
pub const RAW_EVIDENCE_COUNT_LIMIT:usize=8192;
pub const RAW_EVIDENCE_OVERHEAD:usize=442;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum EvidenceKind{ArchivedAttempt,Finality,Succession}
impl EvidenceKind{
 fn receipt_width(self)->usize{match self{Self::ArchivedAttempt|Self::Finality=>289,Self::Succession=>321}}
 fn overhead(self)->usize{89+self.receipt_width()+64}
 fn maximum(self)->usize{match self{Self::ArchivedAttempt=>ARCHIVED_ATTEMPT_WIDTH*ATTEMPT_LIMIT,Self::Finality=>FINALITY_SUCCESSION_WIDTH*FINALITY_SUCCESSION_LIMIT,Self::Succession=>RAW_SUCCESSION_WIDTH*RAW_SUCCESSION_LIMIT}}
}
pub const RAW_SUCCESSION_EVIDENCE_OVERHEAD:usize=474;
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct EvidenceHead{pub count:u64,pub tip:Hash}
fn decode_finality_interruption(t:&ArchiveTrust<'_>,constitution:Hash,raw:&[u8])->io::Result<FinalityInterruptionReceipt>{
 if raw.len()!=FINALITY_INTERRUPTION_RECEIPT_WIDTH{return Err(bad())}
 let disposition=match raw[176]{0=>FinalityInterruption::Absent,1=>FinalityInterruption::PartialFinality,2=>FinalityInterruption::PartialRegistryWitness,3=>FinalityInterruption::CompleteObserved,4=>FinalityInterruption::Conflicting,_=>return Err(bad())};
 let r=FinalityInterruptionReceipt{binding:raw[40..72].try_into().unwrap(),genesis:raw[72..104].try_into().unwrap(),candidate:raw[104..136].try_into().unwrap(),prior:FinalityHead{count:u64::from_be_bytes(raw[136..144].try_into().unwrap()),tip:raw[144..176].try_into().unwrap()},report:FinalityInterruptionReport{disposition,observed_bytes:usize::try_from(u64::from_be_bytes(raw[177..185].try_into().unwrap())).map_err(|_|bad())?,candidate_bytes:usize::try_from(u64::from_be_bytes(raw[185..193].try_into().unwrap())).map_err(|_|bad())?,observed_digest:raw[193..225].try_into().unwrap()}};
 verify_finality_interruption_receipt(t,constitution,&r,raw,hash(raw))?;Ok(r)
}
fn validate_raw_evidence(t:&ArchiveTrust<'_>,constitution:Hash,binding:Hash,genesis:Hash,kind:EvidenceKind,receipt:&[u8],evidence:&[u8])->io::Result<()>{
 if [constitution,binding,genesis].contains(&[0;32]){return Err(bad())}
 let (len,digest)=match kind{
 EvidenceKind::ArchivedAttempt=>{if evidence.len()>ARCHIVED_ATTEMPT_WIDTH*ATTEMPT_LIMIT{return Err(bad())}let r=decode_interruption(t,constitution,receipt)?;if r.binding!=binding{return Err(bad())}(r.report.observed_bytes,r.report.observed_digest)},
 EvidenceKind::Finality=>{if evidence.len()>FINALITY_SUCCESSION_WIDTH*FINALITY_SUCCESSION_LIMIT{return Err(bad())}let r=decode_finality_interruption(t,constitution,receipt)?;if r.binding!=binding||r.genesis!=genesis{return Err(bad())}(r.report.observed_bytes,r.report.observed_digest)},
 EvidenceKind::Succession=>{if evidence.len()>kind.maximum(){return Err(bad())}let r=decode_succession_receipt(t,constitution,receipt)?;if r.binding!=binding||r.genesis!=genesis{return Err(bad())}(r.report.observed_bytes,r.report.observed_digest)}
 };
 if len!=evidence.len()||digest!=hash(evidence){return Err(bad())}Ok(())
}
fn raw_evidence_body(t:&ArchiveTrust<'_>,constitution:Hash,binding:Hash,genesis:Hash,head:&EvidenceHead,kind:EvidenceKind,receipt:&[u8],evidence:&[u8])->io::Result<Vec<u8>>{
 if head.count>=RAW_EVIDENCE_COUNT_LIMIT as u64||(head.count==0)!=(head.tip==[0;32]){return Err(bad())}
 validate_raw_evidence(t,constitution,binding,genesis,kind,receipt,evidence)?;
 let mut b=b"QZRE\0\x01\0\0".to_vec();b.extend(constitution);b.extend((head.count+1).to_be_bytes());b.extend(head.tip);b.push(match kind{EvidenceKind::ArchivedAttempt=>0,EvidenceKind::Finality=>1,EvidenceKind::Succession=>2});b.extend((evidence.len() as u64).to_be_bytes());b.extend(receipt);b.extend(evidence);Ok(b)
}
fn raw_evidence_message(binding:Hash,genesis:Hash,b:&[u8])->Vec<u8>{let mut m=b"QUARTZ/G252/RAW-EVIDENCE\0".to_vec();m.extend(binding);m.extend(genesis);m.extend(b);m}
pub fn raw_evidence_signing_message(t:&ArchiveTrust<'_>,constitution:Hash,binding:Hash,genesis:Hash,head:&EvidenceHead,kind:EvidenceKind,receipt:&[u8],evidence:&[u8])->io::Result<Vec<u8>>{
 Ok(raw_evidence_message(binding,genesis,&raw_evidence_body(t,constitution,binding,genesis,head,kind,receipt,evidence)?))
}
fn replay_raw_evidence(t:&ArchiveTrust<'_>,constitution:Hash,binding:Hash,genesis:Hash,raw:&[u8])->io::Result<EvidenceHead>{
 if raw.len()>RAW_EVIDENCE_LIMIT||[constitution,binding,genesis].contains(&[0;32]){return Err(bad())}
 let mut head=EvidenceHead{count:0,tip:[0;32]};let mut tail=raw;
 while !tail.is_empty(){
 if tail.len()<RAW_EVIDENCE_OVERHEAD||head.count>=RAW_EVIDENCE_COUNT_LIMIT as u64{return Err(bad())}
 let kind=match tail[80]{0=>EvidenceKind::ArchivedAttempt,1=>EvidenceKind::Finality,2=>EvidenceKind::Succession,_=>return Err(bad())};
 let n=usize::try_from(u64::from_be_bytes(tail[81..89].try_into().unwrap())).map_err(|_|bad())?;
 let size=kind.overhead().checked_add(n).ok_or_else(bad)?;
 let frame=tail.get(..size).ok_or_else(bad)?;let body=&frame[..size-64];
 let canonical=raw_evidence_body(t,constitution,binding,genesis,&head,kind,&frame[89..89+kind.receipt_width()],&frame[89+kind.receipt_width()..size-64])?;
 if canonical.as_slice()!=body{return Err(bad())}
 t.observer.verify_strict(&raw_evidence_message(binding,genesis,body),&Signature::from_bytes(&frame[size-64..].try_into().unwrap())).map_err(|_|bad())?;
 head=EvidenceHead{count:head.count+1,tip:hash(frame)};tail=&tail[size..];
 }Ok(head)
}

pub const RAW_EVIDENCE_MAX_FRAME:usize=ARCHIVED_ATTEMPT_WIDTH*ATTEMPT_LIMIT+RAW_EVIDENCE_OVERHEAD;
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct EvidenceReplay{pub head:EvidenceHead,pub bytes:usize,pub digest:Hash,pub largest_frame:usize}
fn evidence_budget(bytes:usize,count:u64,additional:usize)->io::Result<()>{
 if count>=RAW_EVIDENCE_COUNT_LIMIT as u64||bytes.checked_add(additional).ok_or_else(bad)?>RAW_EVIDENCE_LIMIT{return Err(bad())}Ok(())
}
fn stream_evidence(f:&mut File,t:&ArchiveTrust<'_>,constitution:Hash,binding:Hash,genesis:Hash)->io::Result<EvidenceReplay>{stream_evidence_policy(f,t,constitution,binding,genesis,None)}
fn stream_evidence_policy(f:&mut File,t:&ArchiveTrust<'_>,constitution:Hash,binding:Hash,genesis:Hash,policy:Option<MixedEvidencePolicy>)->io::Result<EvidenceReplay>{
 let length=usize::try_from(f.metadata()?.len()).map_err(|_|bad())?;
 let report=stream_evidence_prefix(f,t,constitution,binding,genesis,policy,length)?;
 if f.metadata()?.len()!=length as u64||f.read(&mut [0u8;1])?!=0{return Err(bad())}Ok(report)
}
fn stream_evidence_prefix(f:&mut File,t:&ArchiveTrust<'_>,constitution:Hash,binding:Hash,genesis:Hash,policy:Option<MixedEvidencePolicy>,length:usize)->io::Result<EvidenceReplay>{
 if [constitution,binding,genesis].contains(&[0;32]){return Err(bad())}
 if length>RAW_EVIDENCE_LIMIT{return Err(bad())}
 f.seek(SeekFrom::Start(0))?;
 let mut bytes=0;let mut largest_frame=0;let mut digest=Sha256::new();
 let mut head=EvidenceHead{count:0,tip:[0;32]};
 while bytes<length{
 if length-bytes<RAW_EVIDENCE_OVERHEAD{return Err(bad())}
 let mut header=[0u8;89];f.read_exact(&mut header)?;
 let kind=match header[80]{0=>EvidenceKind::ArchivedAttempt,1=>EvidenceKind::Finality,2=>EvidenceKind::Succession,_=>return Err(bad())};
 let n=usize::try_from(u64::from_be_bytes(header[81..89].try_into().unwrap())).map_err(|_|bad())?;
 let maximum=kind.maximum();
 if n>maximum{return Err(bad())}
 let size=kind.overhead().checked_add(n).ok_or_else(bad)?;
 evidence_budget(bytes,head.count,size)?;
 if size>length-bytes{return Err(bad())}
 let mut frame=vec![0;size];frame[..89].copy_from_slice(&header);f.read_exact(&mut frame[89..])?;
 if kind==EvidenceKind::Succession{validate_mixed_authority(t,constitution,binding,genesis,policy.ok_or_else(bad)?,&frame[89..89+kind.receipt_width()],&frame[89+kind.receipt_width()..size-64])?;}
 let canonical=raw_evidence_body(t,constitution,binding,genesis,&head,kind,&frame[89..89+kind.receipt_width()],&frame[89+kind.receipt_width()..size-64])?;
 if canonical.as_slice()!=&frame[..size-64]{return Err(bad())}
 drop(canonical);
 t.observer.verify_strict(&mixed_record_message(binding,genesis,&frame[..size-64],policy),&Signature::from_bytes(&frame[size-64..].try_into().unwrap())).map_err(|_|bad())?;
 digest.update(&frame);head=EvidenceHead{count:head.count+1,tip:hash(&frame)};bytes+=size;largest_frame=largest_frame.max(size);
 }
 Ok(EvidenceReplay{head,bytes,digest:digest.finalize().into(),largest_frame})
}
pub fn inspect_raw_evidence_stream(path:&Path,t:&ArchiveTrust<'_>,constitution:Hash,binding:Hash,genesis:Hash,expected:&EvidenceHead)->io::Result<EvidenceReplay>{
 inspect_mixed_inner(path,t,constitution,binding,genesis,expected,None)
}
pub fn inspect_mixed_evidence(path:&Path,t:&ArchiveTrust<'_>,constitution:Hash,binding:Hash,genesis:Hash,expected:&EvidenceHead,policy:MixedEvidencePolicy)->io::Result<EvidenceReplay>{
 if policy.succession_genesis==[0;32]||policy.archive_pin.is_some(){return Err(bad())}inspect_mixed_inner(path,t,constitution,binding,genesis,expected,Some(policy))
}
fn inspect_mixed_inner(path:&Path,t:&ArchiveTrust<'_>,constitution:Hash,binding:Hash,genesis:Hash,expected:&EvidenceHead,policy:Option<MixedEvidencePolicy>)->io::Result<EvidenceReplay>{
 let mut f=open_evidence(path,false)?;f.try_lock_shared().map_err(|_|bad())?;
 let first=stream_evidence_policy(&mut f,t,constitution,binding,genesis,policy)?;
 if &first.head!=expected||stream_evidence_policy(&mut f,t,constitution,binding,genesis,policy)?!=first{return Err(bad())}
 attempt_attached(path,&f)?;Ok(first)
}
pub fn inspect_raw_evidence(path:&Path,t:&ArchiveTrust<'_>,constitution:Hash,binding:Hash,genesis:Hash,expected:&EvidenceHead)->io::Result<EvidenceHead>{
 Ok(inspect_raw_evidence_stream(path,t,constitution,binding,genesis,expected)?.head)
}
/// Record-bounded replay; unchanged canonical G252 bytes and signature domains.
pub fn retain_raw_evidence(path:&Path,t:&ArchiveTrust<'_>,constitution:Hash,binding:Hash,genesis:Hash,expected:&EvidenceHead,kind:EvidenceKind,receipt:&[u8],evidence:&[u8],signature:[u8;64])->io::Result<EvidenceHead>{
 retain_raw_evidence_hook(path,t,constitution,binding,genesis,expected,kind,receipt,evidence,signature,|_|Ok(()),|f,r|f.write_all(r))
}
fn retain_raw_evidence_hook(path:&Path,t:&ArchiveTrust<'_>,constitution:Hash,binding:Hash,genesis:Hash,expected:&EvidenceHead,kind:EvidenceKind,receipt:&[u8],evidence:&[u8],signature:[u8;64],stop:impl Fn(u8)->io::Result<()>,write:impl FnOnce(&mut File,&[u8])->io::Result<()>)->io::Result<EvidenceHead>{
 retain_mixed_hook(path,t,constitution,binding,genesis,expected,kind,receipt,evidence,signature,None,stop,write)
}
pub fn retain_mixed_evidence(path:&Path,t:&ArchiveTrust<'_>,constitution:Hash,binding:Hash,genesis:Hash,expected:&EvidenceHead,kind:EvidenceKind,receipt:&[u8],evidence:&[u8],signature:[u8;64],policy:MixedEvidencePolicy)->io::Result<EvidenceHead>{
 if policy.succession_genesis==[0;32]||policy.archive_pin.is_some(){return Err(bad())}retain_mixed_hook(path,t,constitution,binding,genesis,expected,kind,receipt,evidence,signature,Some(policy),|_|Ok(()),|f,r|f.write_all(r))
}
fn retain_mixed_hook(path:&Path,t:&ArchiveTrust<'_>,constitution:Hash,binding:Hash,genesis:Hash,expected:&EvidenceHead,kind:EvidenceKind,receipt:&[u8],evidence:&[u8],signature:[u8;64],policy:Option<MixedEvidencePolicy>,stop:impl Fn(u8)->io::Result<()>,write:impl FnOnce(&mut File,&[u8])->io::Result<()>)->io::Result<EvidenceHead>{
 let mut f=open_evidence(path,true)?;f.try_lock().map_err(|_|bad())?;
 let prior=stream_evidence_policy(&mut f,t,constitution,binding,genesis,policy)?;
 if &prior.head!=expected{return Err(bad())}
 evidence_budget(prior.bytes,prior.head.count,kind.overhead().checked_add(evidence.len()).ok_or_else(bad)?)?;
 if kind==EvidenceKind::Succession{validate_mixed_authority(t,constitution,binding,genesis,policy.ok_or_else(bad)?,receipt,evidence)?;}
 let mut frame=raw_evidence_body(t,constitution,binding,genesis,&prior.head,kind,receipt,evidence)?;
 t.observer.verify_strict(&mixed_record_message(binding,genesis,&frame,policy),&Signature::from_bytes(&signature)).map_err(|_|bad())?;
 frame.extend(signature);
 attempt_attached(path,&f)?;
 if stream_evidence_policy(&mut f,t,constitution,binding,genesis,policy)?!=prior{return Err(bad())}
 stop(0)?;write(&mut f,&frame)?;stop(1)?;f.sync_all()?;stop(2)?;
 let next=EvidenceHead{count:prior.head.count+1,tip:hash(&frame)};
 let size=frame.len();drop(frame);
 let after=stream_evidence_policy(&mut f,t,constitution,binding,genesis,policy)?;
 if after.head!=next||after.bytes!=prior.bytes+size{return Err(bad())}
 attempt_attached(path,&f)?;Ok(next)
}


pub const RAW_FINALITY_WIDTH:usize=384;
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct RawEvidenceFinality{pub binding:Hash,pub genesis:Hash,pub head:EvidenceHead,pub bytes:u64,pub digest:Hash}
fn raw_finality_body(c:Hash,p:&RawEvidenceFinality)->io::Result<Vec<u8>>{
 if [c,p.binding,p.genesis].contains(&[0;32])||p.head.count>RAW_EVIDENCE_COUNT_LIMIT as u64||p.bytes>RAW_EVIDENCE_LIMIT as u64||p.bytes<p.head.count*RAW_EVIDENCE_OVERHEAD as u64||(p.head.count==0)!=(p.head.tip==[0;32])||(p.head.count==0)!=(p.bytes==0)||(p.bytes==0&&p.digest!=hash(&[])){return Err(bad())}
 let mut b=b"QZRF\0\x01\0\0".to_vec();b.extend(c);b.extend(p.binding);b.extend(p.genesis);b.extend(p.head.count.to_be_bytes());b.extend(p.head.tip);b.extend(p.bytes.to_be_bytes());b.extend(p.digest);b.extend((RAW_EVIDENCE_LIMIT as u64).to_be_bytes());Ok(b)
}
pub fn raw_finality_messages(t:&ArchiveTrust<'_>,c:Hash,p:&RawEvidenceFinality)->io::Result<[Vec<u8>;3]>{
 let w=&t.trust.witnesses;if w.iter().enumerate().any(|(i,k)|k.is_weak()||w[..i].contains(k)){return Err(bad())}
 let b=raw_finality_body(c,p)?;
 Ok(std::array::from_fn(|i|{let mut m=b"QUARTZ/G255/RAW-FINALITY\0".to_vec();m.push(i as u8);for k in w{m.extend(k.as_bytes());}m.extend(&b);m}))
}
pub fn assemble_raw_finality(t:&ArchiveTrust<'_>,c:Hash,p:&RawEvidenceFinality,sigs:[[u8;64];3])->io::Result<Vec<u8>>{
 let m=raw_finality_messages(t,c,p)?;let mut b=raw_finality_body(c,p)?;
 for i in 0..3{t.trust.witnesses[i].verify_strict(&m[i],&Signature::from_bytes(&sigs[i])).map_err(|_|bad())?;b.extend(sigs[i]);}Ok(b)
}
pub fn verify_raw_finality(t:&ArchiveTrust<'_>,c:Hash,p:&RawEvidenceFinality,raw:&[u8],fixed:Hash)->io::Result<Hash>{
 if raw.len()!=RAW_FINALITY_WIDTH||hash(raw)!=fixed{return Err(bad())}
 let sigs=std::array::from_fn(|i|raw[192+i*64..256+i*64].try_into().unwrap());
 if assemble_raw_finality(t,c,p,sigs)?.as_slice()!=raw{return Err(bad())}Ok(fixed)
}
pub fn inspect_raw_finality(path:&Path,t:&ArchiveTrust<'_>,c:Hash,p:&RawEvidenceFinality,raw:&[u8],fixed:Hash)->io::Result<EvidenceReplay>{
 verify_raw_finality(t,c,p,raw,fixed)?;
 let r=inspect_raw_evidence_stream(path,t,c,p.binding,p.genesis,&p.head)?;
 if r.bytes as u64!=p.bytes||r.digest!=p.digest{return Err(bad())}Ok(r)
}


pub const RAW_SUCCESSION_WIDTH:usize=624;
pub const RAW_SUCCESSION_LIMIT:usize=8192;
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct RawSuccessionHead{pub count:u64,pub tip:Hash}
fn decode_raw_finality(t:&ArchiveTrust<'_>,c:Hash,raw:&[u8])->io::Result<RawEvidenceFinality>{
 if raw.len()!=RAW_FINALITY_WIDTH{return Err(bad())}
 let p=RawEvidenceFinality{binding:raw[40..72].try_into().unwrap(),genesis:raw[72..104].try_into().unwrap(),head:EvidenceHead{count:u64::from_be_bytes(raw[104..112].try_into().unwrap()),tip:raw[112..144].try_into().unwrap()},bytes:u64::from_be_bytes(raw[144..152].try_into().unwrap()),digest:raw[152..184].try_into().unwrap()};
 verify_raw_finality(t,c,&p,raw,hash(raw))?;Ok(p)
}
fn raw_succession_body(h:&RawSuccessionHead,raw:&[u8])->io::Result<Vec<u8>>{
 if h.count>=RAW_SUCCESSION_LIMIT as u64||(h.count==0)!=(h.tip==[0;32])||raw.len()!=RAW_FINALITY_WIDTH{return Err(bad())}
 let mut b=b"QZRS\0\x01\0\0".to_vec();b.extend((h.count+1).to_be_bytes());b.extend(h.tip);b.extend(raw);Ok(b)
}
pub fn raw_succession_messages(t:&ArchiveTrust<'_>,c:Hash,h:&RawSuccessionHead,raw:&[u8])->io::Result<[Vec<u8>;3]>{
 decode_raw_finality(t,c,raw)?;let b=raw_succession_body(h,raw)?;
 Ok(std::array::from_fn(|i|{let mut m=b"QUARTZ/G257/RAW-SUCCESSION\0".to_vec();m.push(i as u8);for k in &t.trust.witnesses{m.extend(k.as_bytes());}m.extend(&b);m}))
}
pub fn assemble_raw_successor(t:&ArchiveTrust<'_>,c:Hash,h:&RawSuccessionHead,raw:&[u8],sigs:[[u8;64];3])->io::Result<Vec<u8>>{
 let m=raw_succession_messages(t,c,h,raw)?;let mut b=raw_succession_body(h,raw)?;
 for i in 0..3{t.trust.witnesses[i].verify_strict(&m[i],&Signature::from_bytes(&sigs[i])).map_err(|_|bad())?;b.extend(sigs[i]);}Ok(b)
}
fn replay_raw_successors(t:&ArchiveTrust<'_>,c:Hash,binding:Hash,genesis:Hash,pin:Hash,raw:&[u8])->io::Result<(RawSuccessionHead,Vec<RawEvidenceFinality>)>{
 if [c,binding,genesis,pin].contains(&[0;32])||raw.len()>RAW_SUCCESSION_WIDTH*RAW_SUCCESSION_LIMIT||raw.len()%RAW_SUCCESSION_WIDTH!=0{return Err(bad())}
 let mut h=RawSuccessionHead{count:0,tip:[0;32]};let mut checkpoints:Vec<RawEvidenceFinality>=Vec::new();
 for f in raw.chunks_exact(RAW_SUCCESSION_WIDTH){
 if h.count==0&&hash(f)!=pin{return Err(bad())}
 let r=&f[48..432];let p=decode_raw_finality(t,c,r)?;
 if p.binding!=binding||p.genesis!=genesis{return Err(bad())}
 let sigs=std::array::from_fn(|i|f[432+i*64..496+i*64].try_into().unwrap());
 if assemble_raw_successor(t,c,&h,r,sigs)?.as_slice()!=f{return Err(bad())}
 if let Some(old)=checkpoints.last(){if p.head.count<=old.head.count||p.bytes<=old.bytes{return Err(bad())}}
 checkpoints.push(p);h=RawSuccessionHead{count:h.count+1,tip:hash(f)};
 }Ok((h,checkpoints))
}
/// Authenticate the complete inventory and every checkpoint prefix in one pass.
fn raw_checkpoint_stream(f:&mut File,t:&ArchiveTrust<'_>,c:Hash,binding:Hash,genesis:Hash,checkpoints:&[RawEvidenceFinality])->io::Result<EvidenceReplay>{
 let length=usize::try_from(f.metadata()?.len()).map_err(|_|bad())?;
 if length>RAW_EVIDENCE_LIMIT{return Err(bad())}f.seek(SeekFrom::Start(0))?;
 let mut bytes=0;let mut largest_frame=0;let mut digest=Sha256::new();let mut head=EvidenceHead{count:0,tip:[0;32]};let mut pos=0;
 loop{
 if let Some(p)=checkpoints.get(pos){if p.head.count==head.count{let d:Hash=digest.clone().finalize().into();if p.head!=head||p.bytes!=bytes as u64||p.digest!=d{return Err(bad())}pos+=1;}}
 if bytes==length{break}
 if length-bytes<RAW_EVIDENCE_OVERHEAD{return Err(bad())}
 let mut header=[0;89];f.read_exact(&mut header)?;
 let kind=match header[80]{0=>EvidenceKind::ArchivedAttempt,1=>EvidenceKind::Finality,_=>return Err(bad())};
 let n=usize::try_from(u64::from_be_bytes(header[81..89].try_into().unwrap())).map_err(|_|bad())?;
 let max=kind.maximum();
 if n>max{return Err(bad())}let size=kind.overhead().checked_add(n).ok_or_else(bad)?;
 evidence_budget(bytes,head.count,size)?;if size>length-bytes{return Err(bad())}
 let mut frame=vec![0;size];frame[..89].copy_from_slice(&header);f.read_exact(&mut frame[89..])?;
 let canonical=raw_evidence_body(t,c,binding,genesis,&head,kind,&frame[89..89+kind.receipt_width()],&frame[89+kind.receipt_width()..size-64])?;
 if canonical.as_slice()!=&frame[..size-64]{return Err(bad())}drop(canonical);
 t.observer.verify_strict(&raw_evidence_message(binding,genesis,&frame[..size-64]),&Signature::from_bytes(&frame[size-64..].try_into().unwrap())).map_err(|_|bad())?;
 digest.update(&frame);head=EvidenceHead{count:head.count+1,tip:hash(&frame)};bytes+=size;largest_frame=largest_frame.max(size);
 }
 if pos!=checkpoints.len()||f.metadata()?.len()!=length as u64||f.read(&mut [0;1])?!=0{return Err(bad())}
 Ok(EvidenceReplay{head,bytes,digest:digest.finalize().into(),largest_frame})
}
fn raw_succession_inner(evidence:&Path,ledger:&Path,t:&ArchiveTrust<'_>,c:Hash,binding:Hash,genesis:Hash,pin:Hash,expected:&RawSuccessionHead,candidate:Option<&[u8]>)->io::Result<RawSuccessionHead>{
 raw_succession_hook(evidence,ledger,t,c,binding,genesis,pin,expected,candidate,|_|Ok(()),|f,r|f.write_all(r))
}
fn raw_succession_hook(evidence:&Path,ledger:&Path,t:&ArchiveTrust<'_>,c:Hash,binding:Hash,genesis:Hash,pin:Hash,expected:&RawSuccessionHead,candidate:Option<&[u8]>,stop:impl Fn(u8)->io::Result<()>,write:impl FnOnce(&mut File,&[u8])->io::Result<()>)->io::Result<RawSuccessionHead>{
 let mut lf=open_evidence(ledger,candidate.is_some())?;if candidate.is_some(){lf.try_lock().map_err(|_|bad())?;}else{lf.try_lock_shared().map_err(|_|bad())?;}
 let mut ef=open_evidence(evidence,false)?;ef.try_lock_shared().map_err(|_|bad())?;
 if Identity::same(&lf.metadata()?,&ef.metadata()?){return Err(bad())}
 let limit=RAW_SUCCESSION_WIDTH*RAW_SUCCESSION_LIMIT;let mut bytes=read_bounded(&mut lf,limit)?;
 let (mut head,mut checkpoints)=replay_raw_successors(t,c,binding,genesis,pin,&bytes)?;
 if &head!=expected{return Err(bad())}
 let prior=raw_checkpoint_stream(&mut ef,t,c,binding,genesis,&checkpoints)?;
 if let Some(frame)=candidate{
 if frame.len()!=RAW_SUCCESSION_WIDTH||head.count>=RAW_SUCCESSION_LIMIT as u64{return Err(bad())}
 let mut next=bytes.clone();next.extend(frame);
 let (h,p)=replay_raw_successors(t,c,binding,genesis,pin,&next)?;
 let last=p.last().ok_or_else(bad)?;
 if last.head!=prior.head||last.bytes!=prior.bytes as u64||last.digest!=prior.digest{return Err(bad())}
 attempt_attached(ledger,&lf)?;attempt_attached(evidence,&ef)?;
 if read_bounded(&mut lf,limit)?!=bytes||raw_checkpoint_stream(&mut ef,t,c,binding,genesis,&p)?!=prior{return Err(bad())}
 stop(0)?;write(&mut lf,frame)?;stop(1)?;lf.sync_all()?;stop(2)?;bytes=next;head=h;checkpoints=p;
 }
 if read_bounded(&mut lf,limit)?!=bytes||raw_checkpoint_stream(&mut ef,t,c,binding,genesis,&checkpoints)?!=prior{return Err(bad())}
 attempt_attached(ledger,&lf)?;attempt_attached(evidence,&ef)?;Ok(head)
}
pub fn inspect_raw_succession(evidence:&Path,ledger:&Path,t:&ArchiveTrust<'_>,c:Hash,binding:Hash,genesis:Hash,pin:Hash,expected:&RawSuccessionHead)->io::Result<RawSuccessionHead>{
 raw_succession_inner(evidence,ledger,t,c,binding,genesis,pin,expected,None)
}
pub fn retain_raw_successor(evidence:&Path,ledger:&Path,t:&ArchiveTrust<'_>,c:Hash,binding:Hash,genesis:Hash,pin:Hash,expected:&RawSuccessionHead,frame:&[u8])->io::Result<RawSuccessionHead>{
 raw_succession_inner(evidence,ledger,t,c,binding,genesis,pin,expected,Some(frame))
}


#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum RawSuccessionInterruption{Absent,PartialHeader,PartialFinality,PartialSignatures,CompleteObserved,Conflicting}
#[derive(Debug)]
pub struct RawSuccessionInterruptionReport{pub disposition:RawSuccessionInterruption,pub observed_bytes:usize,pub observed_digest:Hash,pub candidate_bytes:usize}
/// Read-only classification under two retained shared locks. The fixed candidate
/// digest must originate outside this observation. No repair is attempted.
pub fn inspect_raw_succession_interruption(evidence:&Path,ledger:&Path,t:&ArchiveTrust<'_>,c:Hash,binding:Hash,genesis:Hash,pin:Hash,expected:&RawSuccessionHead,candidate:&[u8],candidate_pin:Hash)->io::Result<RawSuccessionInterruptionReport>{
 if candidate.len()!=RAW_SUCCESSION_WIDTH||hash(candidate)!=candidate_pin||expected.count>=RAW_SUCCESSION_LIMIT as u64{return Err(bad())}
 let mut lf=open_evidence(ledger,false)?;lf.try_lock_shared().map_err(|_|bad())?;
 let mut ef=open_evidence(evidence,false)?;ef.try_lock_shared().map_err(|_|bad())?;
 if Identity::same(&lf.metadata()?,&ef.metadata()?){return Err(bad())}
 let limit=RAW_SUCCESSION_WIDTH*RAW_SUCCESSION_LIMIT;
 let bytes=read_bounded(&mut lf,limit)?;
 let boundary=expected.count as usize*RAW_SUCCESSION_WIDTH;
 let prefix=bytes.get(..boundary).ok_or_else(bad)?;
 let (head,_)=replay_raw_successors(t,c,binding,genesis,pin,prefix)?;
 if &head!=expected{return Err(bad())}
 let mut proposed=prefix.to_vec();proposed.extend(candidate);
 let (_,checkpoints)=replay_raw_successors(t,c,binding,genesis,pin,&proposed)?;
 let prior=raw_checkpoint_stream(&mut ef,t,c,binding,genesis,&checkpoints)?;
 let last=checkpoints.last().ok_or_else(bad)?;
 if last.head!=prior.head||last.bytes!=prior.bytes as u64||last.digest!=prior.digest{return Err(bad())}
 let tail=&bytes[boundary..];let n=tail.len();
 let disposition=if !candidate.starts_with(tail){RawSuccessionInterruption::Conflicting}else if n==0{RawSuccessionInterruption::Absent}else if n<48{RawSuccessionInterruption::PartialHeader}else if n<432{RawSuccessionInterruption::PartialFinality}else if n<624{RawSuccessionInterruption::PartialSignatures}else{RawSuccessionInterruption::CompleteObserved};
 if read_bounded(&mut lf,limit)?!=bytes||raw_checkpoint_stream(&mut ef,t,c,binding,genesis,&checkpoints)?!=prior{return Err(bad())}
 attempt_attached(ledger,&lf)?;attempt_attached(evidence,&ef)?;
 Ok(RawSuccessionInterruptionReport{disposition,observed_bytes:bytes.len(),observed_digest:hash(&bytes),candidate_bytes:n})
}


pub const RAW_SUCCESSION_RECEIPT_WIDTH:usize=321;
pub struct RawSuccessionReceipt{pub binding:Hash,pub genesis:Hash,pub succession_genesis:Hash,pub candidate:Hash,pub prior:RawSuccessionHead,pub report:RawSuccessionInterruptionReport}
fn succession_receipt_body(c:Hash,r:&RawSuccessionReceipt)->io::Result<Vec<u8>>{
 if [c,r.binding,r.genesis,r.succession_genesis,r.candidate].contains(&[0;32])||r.prior.count>=RAW_SUCCESSION_LIMIT as u64||(r.prior.count==0)!=(r.prior.tip==[0;32]){return Err(bad())}
 let n=r.report.candidate_bytes;
 if r.report.observed_bytes>RAW_SUCCESSION_WIDTH*RAW_SUCCESSION_LIMIT||r.report.observed_bytes!=(r.prior.count as usize*RAW_SUCCESSION_WIDTH).checked_add(n).ok_or_else(bad)?{return Err(bad())}
 let code=match r.report.disposition{RawSuccessionInterruption::Absent if n==0=>0,RawSuccessionInterruption::PartialHeader if (1..48).contains(&n)=>1,RawSuccessionInterruption::PartialFinality if (48..432).contains(&n)=>2,RawSuccessionInterruption::PartialSignatures if (432..624).contains(&n)=>3,RawSuccessionInterruption::CompleteObserved if n==624=>4,RawSuccessionInterruption::Conflicting if n>0=>5,_=>return Err(bad())};
 let mut b=b"QZSI\0\x01\0\0".to_vec();b.extend(c);b.extend(r.binding);b.extend(r.genesis);b.extend(r.succession_genesis);b.extend(r.candidate);b.extend(r.prior.count.to_be_bytes());b.extend(r.prior.tip);b.push(code);b.extend((r.report.observed_bytes as u64).to_be_bytes());b.extend((n as u64).to_be_bytes());b.extend(r.report.observed_digest);Ok(b)
}
fn succession_receipt_message(b:&[u8])->Vec<u8>{let mut m=b"QUARTZ/G260/SUCCESSION-INTERRUPTION\0".to_vec();m.extend(b);m}
pub fn succession_receipt_signing_message(c:Hash,r:&RawSuccessionReceipt)->io::Result<Vec<u8>>{Ok(succession_receipt_message(&succession_receipt_body(c,r)?))}
pub fn assemble_succession_receipt(t:&ArchiveTrust<'_>,c:Hash,r:&RawSuccessionReceipt,sig:[u8;64])->io::Result<Vec<u8>>{
 let mut b=succession_receipt_body(c,r)?;t.observer.verify_strict(&succession_receipt_message(&b),&Signature::from_bytes(&sig)).map_err(|_|bad())?;b.extend(sig);Ok(b)
}
pub fn verify_succession_receipt(t:&ArchiveTrust<'_>,c:Hash,r:&RawSuccessionReceipt,raw:&[u8],fixed:Hash)->io::Result<Hash>{
 if raw.len()!=RAW_SUCCESSION_RECEIPT_WIDTH||hash(raw)!=fixed{return Err(bad())}
 if assemble_succession_receipt(t,c,r,raw[257..].try_into().unwrap())?.as_slice()!=raw{return Err(bad())}Ok(fixed)
}
pub fn observe_signed_succession_interruption(evidence:&Path,ledger:&Path,t:&ArchiveTrust<'_>,c:Hash,binding:Hash,genesis:Hash,pin:Hash,expected:&RawSuccessionHead,candidate:&[u8],candidate_pin:Hash,sign:impl FnOnce(&[u8])->[u8;64])->io::Result<(RawSuccessionReceipt,Vec<u8>)>{
 let report=inspect_raw_succession_interruption(evidence,ledger,t,c,binding,genesis,pin,expected,candidate,candidate_pin)?;
 let r=RawSuccessionReceipt{binding,genesis,succession_genesis:pin,candidate:candidate_pin,prior:expected.clone(),report};
 let sig=sign(&succession_receipt_signing_message(c,&r)?);let raw=assemble_succession_receipt(t,c,&r,sig)?;Ok((r,raw))
}


fn decode_succession_receipt(t:&ArchiveTrust<'_>,c:Hash,raw:&[u8])->io::Result<RawSuccessionReceipt>{
 if raw.len()!=RAW_SUCCESSION_RECEIPT_WIDTH{return Err(bad())}
 let disposition=match raw[208]{0=>RawSuccessionInterruption::Absent,1=>RawSuccessionInterruption::PartialHeader,2=>RawSuccessionInterruption::PartialFinality,3=>RawSuccessionInterruption::PartialSignatures,4=>RawSuccessionInterruption::CompleteObserved,5=>RawSuccessionInterruption::Conflicting,_=>return Err(bad())};
 let r=RawSuccessionReceipt{binding:raw[40..72].try_into().unwrap(),genesis:raw[72..104].try_into().unwrap(),succession_genesis:raw[104..136].try_into().unwrap(),candidate:raw[136..168].try_into().unwrap(),prior:RawSuccessionHead{count:u64::from_be_bytes(raw[168..176].try_into().unwrap()),tip:raw[176..208].try_into().unwrap()},report:RawSuccessionInterruptionReport{disposition,observed_bytes:usize::try_from(u64::from_be_bytes(raw[209..217].try_into().unwrap())).map_err(|_|bad())?,candidate_bytes:usize::try_from(u64::from_be_bytes(raw[217..225].try_into().unwrap())).map_err(|_|bad())?,observed_digest:raw[225..257].try_into().unwrap()}};
 verify_succession_receipt(t,c,&r,raw,hash(raw))?;Ok(r)
}


#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct MixedEvidencePolicy{pub succession_genesis:Hash,pub archive_pin:Option<Hash>}
fn validate_mixed_authority(t:&ArchiveTrust<'_>,c:Hash,binding:Hash,genesis:Hash,policy:MixedEvidencePolicy,receipt:&[u8],evidence:&[u8])->io::Result<()>{
 let r=decode_succession_receipt(t,c,receipt)?;
 if policy.succession_genesis==[0;32]||r.succession_genesis!=policy.succession_genesis||r.binding!=binding||r.genesis!=genesis{return Err(bad())}
 let boundary=(r.prior.count as usize).checked_mul(RAW_SUCCESSION_WIDTH).ok_or_else(bad)?;
 let prefix=evidence.get(..boundary).ok_or_else(bad)?;
 let (h,_)=replay_raw_successors(t,c,binding,genesis,policy.succession_genesis,prefix)?;
 if h!=r.prior{return Err(bad())}
 // A complete candidate must itself authenticate against the retained prior.
 // Partial/conflicting suffixes remain historical observations, not finality.
 if r.report.disposition==RawSuccessionInterruption::CompleteObserved{
 let tail=&evidence[boundary..];if hash(tail)!=r.candidate{return Err(bad())}
 replay_raw_successors(t,c,binding,genesis,policy.succession_genesis,evidence)?;
 }
 Ok(())
}


pub const MIXED_ARCHIVE_ID_WIDTH:usize=248;
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct MixedArchiveIdentity{pub archive:Hash,pub binding:Hash,pub genesis:Hash,pub succession_genesis:Hash}
fn mixed_identity_body(c:Hash,p:&MixedArchiveIdentity)->io::Result<Vec<u8>>{
 if [c,p.archive,p.binding,p.genesis,p.succession_genesis].contains(&[0;32])||p.archive==p.binding||p.archive==p.genesis||p.archive==p.succession_genesis{return Err(bad())}
 let mut b=b"QZAI\0\x01\0\0".to_vec();b.extend(c);b.extend(p.archive);b.extend(p.binding);b.extend(p.genesis);b.extend(p.succession_genesis);b.extend((RAW_EVIDENCE_LIMIT as u64).to_be_bytes());b.extend((RAW_EVIDENCE_COUNT_LIMIT as u64).to_be_bytes());Ok(b)
}
pub fn mixed_identity_message(c:Hash,p:&MixedArchiveIdentity)->io::Result<Vec<u8>>{
 let mut m=b"QUARTZ/G263/MIXED-ARCHIVE-IDENTITY\0".to_vec();m.extend(mixed_identity_body(c,p)?);Ok(m)
}
pub fn assemble_mixed_identity(t:&ArchiveTrust<'_>,c:Hash,p:&MixedArchiveIdentity,sig:[u8;64])->io::Result<Vec<u8>>{
 t.custodian.verify_strict(&mixed_identity_message(c,p)?,&Signature::from_bytes(&sig)).map_err(|_|bad())?;
 let mut b=mixed_identity_body(c,p)?;b.extend(sig);Ok(b)
}
pub fn verify_mixed_identity(t:&ArchiveTrust<'_>,c:Hash,p:&MixedArchiveIdentity,raw:&[u8],fixed:Hash)->io::Result<()>{
 if raw.len()!=MIXED_ARCHIVE_ID_WIDTH||hash(raw)!=fixed{return Err(bad())}
 if assemble_mixed_identity(t,c,p,raw[184..].try_into().unwrap())?.as_slice()!=raw{return Err(bad())}Ok(())
}


fn mixed_record_message(binding:Hash,genesis:Hash,b:&[u8],policy:Option<MixedEvidencePolicy>)->Vec<u8>{
 if let Some(pin)=policy.and_then(|p|p.archive_pin){let mut m=b"QUARTZ/G263/IDENTIFIED-ARCHIVE\0".to_vec();m.extend(pin);m.extend(binding);m.extend(genesis);m.extend(b);m}else{raw_evidence_message(binding,genesis,b)}
}
pub fn identified_archive_signing_message(t:&ArchiveTrust<'_>,c:Hash,p:&MixedArchiveIdentity,identity:&[u8],pin:Hash,head:&EvidenceHead,kind:EvidenceKind,receipt:&[u8],evidence:&[u8])->io::Result<Vec<u8>>{
 verify_mixed_identity(t,c,p,identity,pin)?;
 let policy=MixedEvidencePolicy{succession_genesis:p.succession_genesis,archive_pin:Some(pin)};
 if kind==EvidenceKind::Succession{validate_mixed_authority(t,c,p.binding,p.genesis,policy,receipt,evidence)?;}
 Ok(mixed_record_message(p.binding,p.genesis,&raw_evidence_body(t,c,p.binding,p.genesis,head,kind,receipt,evidence)?,Some(policy)))
}
pub fn inspect_identified_archive(path:&Path,t:&ArchiveTrust<'_>,c:Hash,p:&MixedArchiveIdentity,identity:&[u8],pin:Hash,head:&EvidenceHead)->io::Result<EvidenceReplay>{
 verify_mixed_identity(t,c,p,identity,pin)?;
 inspect_mixed_inner(path,t,c,p.binding,p.genesis,head,Some(MixedEvidencePolicy{succession_genesis:p.succession_genesis,archive_pin:Some(pin)}))
}
pub fn retain_identified_archive(path:&Path,t:&ArchiveTrust<'_>,c:Hash,p:&MixedArchiveIdentity,identity:&[u8],pin:Hash,head:&EvidenceHead,kind:EvidenceKind,receipt:&[u8],evidence:&[u8],sig:[u8;64])->io::Result<EvidenceHead>{
 verify_mixed_identity(t,c,p,identity,pin)?;
 retain_mixed_hook(path,t,c,p.binding,p.genesis,head,kind,receipt,evidence,sig,Some(MixedEvidencePolicy{succession_genesis:p.succession_genesis,archive_pin:Some(pin)}),|_|Ok(()),|f,r|f.write_all(r))
}


pub const EMPTY_ARCHIVE_CHECKPOINT_WIDTH:usize=216;
fn empty_archive_body(c:Hash,pin:Hash)->io::Result<Vec<u8>>{
 if c==[0;32]||pin==[0;32]{return Err(bad())}
 let mut b=b"QZAE\0\x01\0\0".to_vec();b.extend(c);b.extend(pin);b.extend(0u64.to_be_bytes());b.extend([0;32]);b.extend(0u64.to_be_bytes());b.extend(hash(&[]));Ok(b)
}
pub fn empty_archive_message(c:Hash,pin:Hash)->io::Result<Vec<u8>>{
 let mut m=b"QUARTZ/G265/EMPTY-ARCHIVE\0".to_vec();m.extend(empty_archive_body(c,pin)?);Ok(m)
}
pub fn assemble_empty_archive(t:&ArchiveTrust<'_>,c:Hash,pin:Hash,sig:[u8;64])->io::Result<Vec<u8>>{
 t.custodian.verify_strict(&empty_archive_message(c,pin)?,&Signature::from_bytes(&sig)).map_err(|_|bad())?;
 let mut b=empty_archive_body(c,pin)?;b.extend(sig);Ok(b)
}
pub fn inspect_empty_archive(path:&Path,t:&ArchiveTrust<'_>,c:Hash,p:&MixedArchiveIdentity,identity:&[u8],pin:Hash,checkpoint:&[u8],fixed:Hash)->io::Result<EvidenceReplay>{
 verify_mixed_identity(t,c,p,identity,pin)?;
 if checkpoint.len()!=EMPTY_ARCHIVE_CHECKPOINT_WIDTH||hash(checkpoint)!=fixed{return Err(bad())}
 if assemble_empty_archive(t,c,pin,checkpoint[152..].try_into().map_err(|_|bad())?)?.as_slice()!=checkpoint{return Err(bad())}
 inspect_identified_archive(path,t,c,p,identity,pin,&EvidenceHead{count:0,tip:[0;32]})
}


#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ArchiveAppendDisposition{Absent,PartialHeader,PartialReceipt,PartialEvidence,PartialSignature,CompleteObserved,Conflicting}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct ArchiveAppendReport{pub disposition:ArchiveAppendDisposition,pub observed_bytes:usize,pub observed_digest:Hash,pub candidate_bytes:usize}
/// Read-only inspection of a fixed prior inventory and independently pinned candidate.
/// The prior is streamed and the suffix is bounded by the proposed frame.
pub fn inspect_identified_interruption(path:&Path,t:&ArchiveTrust<'_>,c:Hash,p:&MixedArchiveIdentity,identity:&[u8],pin:Hash,prior:&EvidenceReplay,kind:EvidenceKind,receipt:&[u8],evidence:&[u8],sig:[u8;64],candidate_pin:Hash)->io::Result<ArchiveAppendReport>{
 let m=identified_archive_signing_message(t,c,p,identity,pin,&prior.head,kind,receipt,evidence)?;
 t.observer.verify_strict(&m,&Signature::from_bytes(&sig)).map_err(|_|bad())?;
 let mut frame=raw_evidence_body(t,c,p.binding,p.genesis,&prior.head,kind,receipt,evidence)?;frame.extend(sig);
 if hash(&frame)!=candidate_pin{return Err(bad())}
 evidence_budget(prior.bytes,prior.head.count,frame.len())?;
 let policy=Some(MixedEvidencePolicy{succession_genesis:p.succession_genesis,archive_pin:Some(pin)});
 let mut f=open_evidence(path,false)?;f.try_lock_shared().map_err(|_|bad())?;
 let length=usize::try_from(f.metadata()?.len()).map_err(|_|bad())?;
 if length<prior.bytes||length>RAW_EVIDENCE_LIMIT||length-prior.bytes>RAW_EVIDENCE_MAX_FRAME{return Err(bad())}
 let mut scan=||->io::Result<(EvidenceReplay,Vec<u8>,Hash)>{
 let r=stream_evidence_prefix(&mut f,t,c,p.binding,p.genesis,policy,prior.bytes)?;
 if &r!=prior{return Err(bad())}
 let mut tail=vec![0;length-prior.bytes];f.read_exact(&mut tail)?;
 if f.read(&mut [0;1])?!=0||f.metadata()?.len()!=length as u64{return Err(bad())}
 f.seek(SeekFrom::Start(0))?;let mut digest=Sha256::new();let mut remaining=length;let mut buf=[0;65536];
 while remaining>0{let n=remaining.min(buf.len());f.read_exact(&mut buf[..n])?;digest.update(&buf[..n]);remaining-=n;}
 Ok((r,tail,digest.finalize().into()))
 };
 let first=scan()?;if scan()?!=first{return Err(bad())}drop(scan);attempt_attached(path,&f)?;
 let n=first.1.len();let end=89+kind.receipt_width();
 let disposition=if !frame.starts_with(&first.1){ArchiveAppendDisposition::Conflicting}else if n==0{ArchiveAppendDisposition::Absent}else if n<89{ArchiveAppendDisposition::PartialHeader}else if n<end{ArchiveAppendDisposition::PartialReceipt}else if n<frame.len()-64{ArchiveAppendDisposition::PartialEvidence}else if n<frame.len(){ArchiveAppendDisposition::PartialSignature}else{ArchiveAppendDisposition::CompleteObserved};
 Ok(ArchiveAppendReport{disposition,observed_bytes:length,observed_digest:first.2,candidate_bytes:n})
}

#[cfg(test)]
mod tests{
 use super::*;use ed25519_dalek::{SigningKey,Signer};
 fn keys()->[SigningKey;6]{[1,2,3,4,5,6].map(|n|SigningKey::from_bytes(&[n;32]))}
 fn path(n:&str)->std::path::PathBuf{let p=std::env::temp_dir().join(format!("g201-{}-{}",std::process::id(),n));File::create(&p).unwrap();p}
 fn journal(k:&SigningKey)->Vec<u8>{let mut out=Vec::new();for i in 0..2{let mut r=vec![i as u8+1];r.extend([8;32]);r.extend([9;32]);let mut m=b"QUARTZ/G195\0".to_vec();m.extend([7;32]);m.extend((i as u64).to_be_bytes());m.extend(&r);r.extend(k.sign(&m).to_bytes());out.extend(r);}out}
 fn fixture(n:&str)->(std::path::PathBuf,[SigningKey;6],Store,Vec<u8>,JournalPin,Anchor){
 let p=path(n);let k=keys();let j=journal(&k[3]);let mut s=Store::open_unpinned(&p,[k[0].verifying_key(),k[1].verifying_key(),k[2].verifying_key()],[7;32],[8;32],k[3].verifying_key()).unwrap();
 for i in 0..3{s.observe(Evidence{witness:i as u8,journal:j.clone(),signature:k[i].sign(&message([7;32],[8;32],&k[3].verifying_key(),&j)).to_bytes()}).unwrap();}
 let digest=prefix([7;32],[8;32],&k[3].verifying_key(),&j);let jp=JournalPin{records:2,digest,signature:k[4].sign(&journal_pin_message([7;32],[8;32],&k[3].verifying_key(),2,digest)).to_bytes()};
 let ap=s.checkpoint(|m|k[5].sign(m).to_bytes()).unwrap();(p,k,s,j,jp,ap)
 }
 fn admit(s:&Store,k:&[SigningKey;6],j:&[u8],jp:&JournalPin,ap:&Anchor)->bool{s.admitted(j,&k[4].verifying_key(),jp,2,&k[5].verifying_key(),ap,3)}
 #[test]fn both_signed(){let(p,k,s,j,jp,ap)=fixture("both");assert!(admit(&s,&k,&j,&jp,&ap));drop(s);std::fs::remove_file(p).unwrap();}
 #[test]fn journal_forgery(){let(p,k,s,j,mut jp,ap)=fixture("journal");jp.signature[0]^=1;assert!(!admit(&s,&k,&j,&jp,&ap));drop(s);std::fs::remove_file(p).unwrap();}
 #[test]fn archive_forgery(){let(p,k,s,j,jp,mut ap)=fixture("archive");ap.signature[0]^=1;assert!(!admit(&s,&k,&j,&jp,&ap));drop(s);std::fs::remove_file(p).unwrap();}
 #[test]fn stale_minimums(){let(p,k,s,j,jp,ap)=fixture("minimum");assert!(!s.admitted(&j,&k[4].verifying_key(),&jp,3,&k[5].verifying_key(),&ap,3));assert!(!s.admitted(&j,&k[4].verifying_key(),&jp,2,&k[5].verifying_key(),&ap,4));drop(s);std::fs::remove_file(p).unwrap();}
 #[test]fn role_reuse(){let(p,k,s,j,mut jp,ap)=fixture("roles");jp.signature=k[5].sign(&journal_pin_message([7;32],[8;32],&k[3].verifying_key(),2,jp.digest)).to_bytes();assert!(!s.admitted(&j,&k[5].verifying_key(),&jp,2,&k[5].verifying_key(),&ap,3));drop(s);std::fs::remove_file(p).unwrap();}
 #[test]fn changed_bytes(){let(p,k,s,mut j,jp,ap)=fixture("bytes");j[1]^=1;assert!(!admit(&s,&k,&j,&jp,&ap));drop(s);std::fs::remove_file(p).unwrap();}
 fn pair(n:&str,change:bool){
 let(p,k,s,j,jp,ap)=fixture(n);drop(s);let q=path(&format!("{n}-journal"));std::fs::write(&q,&j).unwrap();
 let ja=k[4].verifying_key();let aa=k[5].verifying_key();
 let t=Trust{witnesses:[k[0].verifying_key(),k[1].verifying_key(),k[2].verifying_key()],ledger:[7;32],genesis:[8;32],writer:k[3].verifying_key(),journal_authority:&ja,journal_pin:&jp,journal_minimum:2,archive_authority:&aa,archive_pin:&ap,archive_minimum:3};
 let r=observe_inner(&q,&p,[1;32],&t,||{if change{std::fs::write(&q,b"changed")?;}Ok(())});
 if change{assert!(r.is_err())}else{let a=r.unwrap();let b=observe_pair(&q,&p,[2;32],&t).unwrap();assert_ne!(a.receipt,b.receipt);assert_eq!(a.journal,b.journal);assert!(observe_pair(&q,&p,[0;32],&t).is_err());}
 std::fs::remove_file(p).unwrap();std::fs::remove_file(q).unwrap();
 }
 #[test]fn coherent_receipt(){pair("coherent",false)}
 #[test]fn changed_during_observation(){pair("changed",true)}
 #[test]fn signed_session(){
 let(p,k,s,j,jp,ap)=fixture("signed-session");drop(s);let q=path("signed-session-journal");std::fs::write(&q,&j).unwrap();
 let ja=k[4].verifying_key();let aa=k[5].verifying_key();let observer=SigningKey::from_bytes(&[7;32]);
 let t=Trust{witnesses:[k[0].verifying_key(),k[1].verifying_key(),k[2].verifying_key()],ledger:[7;32],genesis:[8;32],writer:k[3].verifying_key(),journal_authority:&ja,journal_pin:&jp,journal_minimum:2,archive_authority:&aa,archive_pin:&ap,archive_minimum:3};
 assert!(Sessions::new(ja,&t).is_err());let mut g=Sessions::new(observer.verifying_key(),&t).unwrap();
 assert!(g.issue([0;32]).is_err());g.issue([1;32]).unwrap();assert!(g.issue([1;32]).is_err());
 let mut r=g.sign_observation(&q,&p,[1;32],&t,|m|observer.sign(m).to_bytes()).unwrap();
 assert!(g.consume([2;32],&r).is_err());r.observation.archive[0]^=1;assert!(g.consume([1;32],&r).is_err());r.observation.archive[0]^=1;
 g.consume([1;32],&r).unwrap();assert!(g.consume([1;32],&r).is_err());
 std::fs::remove_file(p).unwrap();std::fs::remove_file(q).unwrap();
 }

 #[test]fn durable_restart(){
 let(p,k,s,j,jp,ap)=fixture("durable");drop(s);let q=path("durable-journal");std::fs::write(&q,&j).unwrap();let l=path("durable-ledger");
 let ja=k[4].verifying_key();let aa=k[5].verifying_key();let observer=SigningKey::from_bytes(&[7;32]);let authority=SigningKey::from_bytes(&[8;32]);
 let t=Trust{witnesses:[k[0].verifying_key(),k[1].verifying_key(),k[2].verifying_key()],ledger:[7;32],genesis:[8;32],writer:k[3].verifying_key(),journal_authority:&ja,journal_pin:&jp,journal_minimum:2,archive_authority:&aa,archive_pin:&ap,archive_minimum:3};
 let mut g=DurableSessions::open(&l,observer.verifying_key(),authority.verifying_key(),&t).unwrap();g.issue([1;32],|m|authority.sign(m).to_bytes()).unwrap();drop(g);
 let mut g=DurableSessions::open(&l,observer.verifying_key(),authority.verifying_key(),&t).unwrap();
 let r=g.sign_observation(&q,&p,[1;32],&t,|m|observer.sign(m).to_bytes()).unwrap();g.consume([1;32],&r,|m|authority.sign(m).to_bytes()).unwrap();drop(g);
 let mut g=DurableSessions::open(&l,observer.verifying_key(),authority.verifying_key(),&t).unwrap();assert!(g.consume([1;32],&r,|m|authority.sign(m).to_bytes()).is_err());assert!(g.issue([1;32],|m|authority.sign(m).to_bytes()).is_err());drop(g);
 OpenOptions::new().append(true).open(&l).unwrap().write_all(&[0]).unwrap();assert!(DurableSessions::open(&l,observer.verifying_key(),authority.verifying_key(),&t).is_err());
 for f in [p,q,l]{std::fs::remove_file(f).unwrap();}
 }

 #[test]fn anchored_consumption(){
 let(p,k,s,j,jp,ap)=fixture("anchored");drop(s);let q=path("anchored-journal");std::fs::write(&q,&j).unwrap();let l=path("anchored-ledger");
 let ja=k[4].verifying_key();let aa=k[5].verifying_key();let observer=SigningKey::from_bytes(&[7;32]);let authority=SigningKey::from_bytes(&[8;32]);let anchor=SigningKey::from_bytes(&[9;32]);
 let t=Trust{witnesses:[k[0].verifying_key(),k[1].verifying_key(),k[2].verifying_key()],ledger:[7;32],genesis:[8;32],writer:k[3].verifying_key(),journal_authority:&ja,journal_pin:&jp,journal_minimum:2,archive_authority:&aa,archive_pin:&ap,archive_minimum:3};
 let genesis=AnchoredSessions::genesis_pin(observer.verifying_key(),&authority.verifying_key(),&anchor.verifying_key(),&t,|m|anchor.sign(m).to_bytes()).unwrap();
 let open=|pin:&SessionPin,min|AnchoredSessions::open(&l,observer.verifying_key(),authority.verifying_key(),&t,anchor.verifying_key(),pin,min);
 let mut g=open(&genesis,0).unwrap();g.issue([1;32],|m|authority.sign(m).to_bytes()).unwrap();let old=g.checkpoint(|m|anchor.sign(m).to_bytes()).unwrap();
 let r=g.sign_observation(&q,&p,[1;32],&t,|m|observer.sign(m).to_bytes()).unwrap();g.consume([1;32],&r,|m|authority.sign(m).to_bytes()).unwrap();let latest=g.checkpoint(|m|anchor.sign(m).to_bytes()).unwrap();drop(g);
 let mut g=open(&latest,2).unwrap();assert!(g.consume([1;32],&r,|m|authority.sign(m).to_bytes()).is_err());drop(g);
 OpenOptions::new().write(true).open(&l).unwrap().set_len(ANCHORED_WIDTH as u64).unwrap();assert!(open(&latest,2).is_err());assert!(open(&old,2).is_err());assert!(open(&old,1).is_ok());
 // Ledger authority cannot fabricate a valid observer signature.
 let mut g=open(&old,1).unwrap();let mut body=[0;193];body[0]=2;body[1..33].copy_from_slice(&[1;32]);g.append(body,|m|authority.sign(m).to_bytes()).unwrap();let forged=g.checkpoint(|m|anchor.sign(m).to_bytes()).unwrap();drop(g);assert!(open(&forged,2).is_err());
 for f in [p,q,l]{std::fs::remove_file(f).unwrap();}
 }

 #[test]fn quarantine_restart(){
 let(p,k,s,j,jp,ap)=fixture("quarantine");drop(s);let q=path("quarantine-journal");std::fs::write(&q,&j).unwrap();let l=path("quarantine-ledger");
 let ja=k[4].verifying_key();let aa=k[5].verifying_key();let observer=SigningKey::from_bytes(&[7;32]);let authority=SigningKey::from_bytes(&[8;32]);let anchor=SigningKey::from_bytes(&[9;32]);
 let t=Trust{witnesses:[k[0].verifying_key(),k[1].verifying_key(),k[2].verifying_key()],ledger:[7;32],genesis:[8;32],writer:k[3].verifying_key(),journal_authority:&ja,journal_pin:&jp,journal_minimum:2,archive_authority:&aa,archive_pin:&ap,archive_minimum:3};
 let genesis=AnchoredSessions::genesis_pin(observer.verifying_key(),&authority.verifying_key(),&anchor.verifying_key(),&t,|m|anchor.sign(m).to_bytes()).unwrap();
 let open=|pin:&SessionPin,min|Quarantine::open(&l,observer.verifying_key(),authority.verifying_key(),&t,anchor.verifying_key(),pin,min);
 let mut g=open(&genesis,0).unwrap();g.issue([1;32],|m|authority.sign(m).to_bytes()).unwrap();
 assert!(g.issue([2;32],|m|authority.sign(m).to_bytes()).is_err());
 let issued=g.candidate(|m|anchor.sign(m).to_bytes()).unwrap();g.acknowledge(&issued).unwrap();
 let r=g.sign_observation(&q,&p,[1;32],&t,|m|observer.sign(m).to_bytes()).unwrap();
 assert_eq!(g.consume_local([1;32],&r,|m|authority.sign(m).to_bytes()).unwrap(),Disposition::Quarantined);
 assert!(g.acknowledge(&issued).is_err());drop(g);
 let mut g=open(&issued,1).unwrap();assert_eq!(g.disposition([1;32]).unwrap(),Disposition::Quarantined);
 assert!(g.issue([1;32],|m|authority.sign(m).to_bytes()).is_err());assert!(g.issue([2;32],|m|authority.sign(m).to_bytes()).is_err());
 let mut final_pin=g.candidate(|m|anchor.sign(m).to_bytes()).unwrap();final_pin.signature[0]^=1;assert!(g.acknowledge(&final_pin).is_err());final_pin.signature[0]^=1;
 g.acknowledge(&final_pin).unwrap();assert_eq!(g.disposition([1;32]).unwrap(),Disposition::Acknowledged);drop(g);
 let mut g=open(&final_pin,2).unwrap();assert_eq!(g.disposition([1;32]).unwrap(),Disposition::Acknowledged);assert!(g.consume_local([1;32],&r,|m|authority.sign(m).to_bytes()).is_err());drop(g);
 for f in [p,q,l]{std::fs::remove_file(f).unwrap();}
 }

 #[test]fn custody_monotonic(){
 let(p,k,s,j,jp,ap)=fixture("custody");drop(s);let q=path("custody-journal");std::fs::write(&q,&j).unwrap();let l=path("custody-ledger");
 let ja=k[4].verifying_key();let aa=k[5].verifying_key();let observer=SigningKey::from_bytes(&[7;32]);let authority=SigningKey::from_bytes(&[8;32]);let anchor=SigningKey::from_bytes(&[9;32]);let custodian=SigningKey::from_bytes(&[10;32]);
 let t=Trust{witnesses:[k[0].verifying_key(),k[1].verifying_key(),k[2].verifying_key()],ledger:[7;32],genesis:[8;32],writer:k[3].verifying_key(),journal_authority:&ja,journal_pin:&jp,journal_minimum:2,archive_authority:&aa,archive_pin:&ap,archive_minimum:3};
 let genesis=AnchoredSessions::genesis_pin(observer.verifying_key(),&authority.verifying_key(),&anchor.verifying_key(),&t,|m|anchor.sign(m).to_bytes()).unwrap();
 let r0=CustodyReceipt{predecessor:[0;32],count:0,head:[0;32],signature:custodian.sign(&genesis_custody_message(observer.verifying_key(),&t,&custodian.verifying_key(),&genesis).unwrap()).to_bytes()};
 let open=|pin:&SessionPin,r:&CustodyReceipt,expected:Hash,min|Custodied::open(&l,observer.verifying_key(),authority.verifying_key(),&t,anchor.verifying_key(),pin,min,custodian.verifying_key(),r,expected);
 let mut g=open(&genesis,&r0,receipt_digest(&r0),0).unwrap();g.issue([1;32],|m|authority.sign(m).to_bytes()).unwrap();
 let p1=g.candidate(|m|anchor.sign(m).to_bytes()).unwrap();
 let r1=CustodyReceipt{predecessor:receipt_digest(&r0),count:p1.count,head:p1.head,signature:custodian.sign(&g.receipt_message(&p1).unwrap()).to_bytes()};
 let tip=g.acknowledge(&p1,&r1).unwrap();assert!(g.acknowledge(&p1,&r1).is_err());
 let r=g.sign_observation(&q,&p,[1;32],&t,|m|observer.sign(m).to_bytes()).unwrap();g.consume_local([1;32],&r,|m|authority.sign(m).to_bytes()).unwrap();drop(g);
 let mut g=open(&p1,&r1,tip,1).unwrap();assert_eq!(g.disposition([1;32]).unwrap(),Disposition::Quarantined);
 let p2=g.candidate(|m|anchor.sign(m).to_bytes()).unwrap();let mut r2=CustodyReceipt{predecessor:tip,count:p2.count,head:p2.head,signature:custodian.sign(&g.receipt_message(&p2).unwrap()).to_bytes()};
 r2.predecessor=[0;32];assert!(g.acknowledge(&p2,&r2).is_err());r2.predecessor=tip;r2.signature[0]^=1;assert!(g.acknowledge(&p2,&r2).is_err());r2.signature[0]^=1;
 let tip2=g.acknowledge(&p2,&r2).unwrap();assert_eq!(g.disposition([1;32]).unwrap(),Disposition::Acknowledged);drop(g);
 assert!(open(&p2,&r2,tip,2).is_err());let g=open(&p2,&r2,tip2,2).unwrap();assert_eq!(g.disposition([1;32]).unwrap(),Disposition::Acknowledged);drop(g);
 for f in [p,q,l]{std::fs::remove_file(f).unwrap();}
 }

 #[test]fn complete_custody_replay(){
 let(p,k,s,j,jp,ap)=fixture("chain");drop(s);let q=path("chain-journal");std::fs::write(&q,&j).unwrap();let l=path("chain-ledger");
 let ja=k[4].verifying_key();let aa=k[5].verifying_key();let observer=SigningKey::from_bytes(&[7;32]);let authority=SigningKey::from_bytes(&[8;32]);let anchor=SigningKey::from_bytes(&[9;32]);let custodian=SigningKey::from_bytes(&[10;32]);
 let t=Trust{witnesses:[k[0].verifying_key(),k[1].verifying_key(),k[2].verifying_key()],ledger:[7;32],genesis:[8;32],writer:k[3].verifying_key(),journal_authority:&ja,journal_pin:&jp,journal_minimum:2,archive_authority:&aa,archive_pin:&ap,archive_minimum:3};
 let genesis=AnchoredSessions::genesis_pin(observer.verifying_key(),&authority.verifying_key(),&anchor.verifying_key(),&t,|m|anchor.sign(m).to_bytes()).unwrap();
 let r0=CustodyReceipt{predecessor:[0;32],count:0,head:[0;32],signature:custodian.sign(&genesis_custody_message(observer.verifying_key(),&t,&custodian.verifying_key(),&genesis).unwrap()).to_bytes()};
 let mut g=Custodied::open(&l,observer.verifying_key(),authority.verifying_key(),&t,anchor.verifying_key(),&genesis,0,custodian.verifying_key(),&r0,receipt_digest(&r0)).unwrap();
 g.issue([1;32],|m|authority.sign(m).to_bytes()).unwrap();let p1=g.candidate(|m|anchor.sign(m).to_bytes()).unwrap();
 let r1=CustodyReceipt{predecessor:receipt_digest(&r0),count:1,head:p1.head,signature:custodian.sign(&g.receipt_message(&p1).unwrap()).to_bytes()};let tip1=g.acknowledge(&p1,&r1).unwrap();
 let r=g.sign_observation(&q,&p,[1;32],&t,|m|observer.sign(m).to_bytes()).unwrap();g.consume_local([1;32],&r,|m|authority.sign(m).to_bytes()).unwrap();
 let p2=g.candidate(|m|anchor.sign(m).to_bytes()).unwrap();let r2=CustodyReceipt{predecessor:tip1,count:2,head:p2.head,signature:custodian.sign(&g.receipt_message(&p2).unwrap()).to_bytes()};let tip2=g.acknowledge(&p2,&r2).unwrap();drop(g);
 let mut entries=vec![CustodyEntry{pin:genesis,receipt:r0},CustodyEntry{pin:p1,receipt:r1},CustodyEntry{pin:p2,receipt:r2}];let bytes=std::fs::read(&l).unwrap();
 let verify=|b:&[u8],e:&[CustodyEntry],tip,min|replay_custody(b,e,observer.verifying_key(),authority.verifying_key(),&t,anchor.verifying_key(),custodian.verifying_key(),tip,min);
 assert_eq!(verify(&bytes,&entries,tip2,2).unwrap().unanchored,0);assert_eq!(verify(&bytes,&entries[..2],tip1,1).unwrap().unanchored,1);
 assert!(verify(&bytes,&entries[1..],tip2,2).is_err());assert!(verify(&bytes,&entries[..2],tip2,2).is_err());
 entries[1].receipt.signature[0]^=1;assert!(verify(&bytes,&entries,tip2,2).is_err());entries[1].receipt.signature[0]^=1;
 entries.swap(1,2);assert!(verify(&bytes,&entries,tip2,2).is_err());entries.swap(1,2);
 let mut corrupt=bytes.clone();corrupt[40]^=1;assert!(verify(&corrupt,&entries,tip2,2).is_err());
 assert!(verify(&bytes[..ANCHORED_WIDTH],&entries,tip2,2).is_err());
 assert!(verify(&bytes[..ANCHORED_WIDTH],&entries[..2],tip1,1).is_ok());
 for f in [p,q,l]{std::fs::remove_file(f).unwrap();}
 }

 #[test]fn canonical_archive(){
 let(p,k,s,j,jp,ap)=fixture("archive210");drop(s);let q=path("archive210-journal");std::fs::write(&q,&j).unwrap();let l=path("archive210-ledger");let a=path("archive210-custody");
 let ja=k[4].verifying_key();let aa=k[5].verifying_key();let observer=SigningKey::from_bytes(&[7;32]);let authority=SigningKey::from_bytes(&[8;32]);let anchor=SigningKey::from_bytes(&[9;32]);let custodian=SigningKey::from_bytes(&[10;32]);
 let t=Trust{witnesses:[k[0].verifying_key(),k[1].verifying_key(),k[2].verifying_key()],ledger:[7;32],genesis:[8;32],writer:k[3].verifying_key(),journal_authority:&ja,journal_pin:&jp,journal_minimum:2,archive_authority:&aa,archive_pin:&ap,archive_minimum:3};
 let at=ArchiveTrust{observer:observer.verifying_key(),authority:authority.verifying_key(),trust:&t,anchor:anchor.verifying_key(),custodian:custodian.verifying_key()};
 let genesis=AnchoredSessions::genesis_pin(at.observer,&at.authority,&at.anchor,&t,|m|anchor.sign(m).to_bytes()).unwrap();
 let r0=CustodyReceipt{predecessor:[0;32],count:0,head:[0;32],signature:custodian.sign(&genesis_custody_message(at.observer,&t,&at.custodian,&genesis).unwrap()).to_bytes()};
 let tip0=receipt_digest(&r0);let e0=CustodyEntry{pin:genesis,receipt:r0};
 assert_eq!(append_custody(&l,&a,&at,[0;32],0,&e0).unwrap().tip,tip0);
 let mut g=Custodied::open(&l,at.observer,at.authority,&t,at.anchor,&e0.pin,0,at.custodian,&e0.receipt,tip0).unwrap();
 g.issue([1;32],|m|authority.sign(m).to_bytes()).unwrap();let p1=g.candidate(|m|anchor.sign(m).to_bytes()).unwrap();
 let r1=CustodyReceipt{predecessor:tip0,count:1,head:p1.head,signature:custodian.sign(&g.receipt_message(&p1).unwrap()).to_bytes()};drop(g);
 let e1=CustodyEntry{pin:p1,receipt:r1};let tip1=receipt_digest(&e1.receipt);
 assert_eq!(recover_archive(&l,&a,&at,tip0,0).unwrap().unanchored,1);
 assert_eq!(append_custody(&l,&a,&at,tip0,0,&e1).unwrap().acknowledged,1);
 assert!(append_custody(&l,&a,&at,tip1,1,&e1).is_err());
 assert_eq!(recover_archive(&l,&a,&at,tip1,1).unwrap().unanchored,0);
 let bytes=std::fs::read(&a).unwrap();assert_eq!(bytes.len(),400);
 let entries=decode_custody(&bytes).unwrap();assert_eq!(encode_custody(&entries[1]).unwrap().as_slice(),&bytes[200..]);
 assert!(decode_custody(&bytes[..399]).is_err());
 let mut corrupt=bytes.clone();corrupt[150]^=1;std::fs::write(&a,&corrupt).unwrap();assert!(recover_archive(&l,&a,&at,tip1,1).is_err());
 std::fs::write(&a,&bytes[..200]).unwrap();assert!(recover_archive(&l,&a,&at,tip1,1).is_err());assert!(recover_archive(&l,&a,&at,tip0,0).is_ok());
 
 let sb=std::fs::read(&l).unwrap();let intent=prepare_intent(&at,&[],&sb,&bytes[..200],&bytes,tip0,tip1,|m|authority.sign(m).to_bytes()).unwrap();
 assert_eq!(classify_transaction(&at,&intent,&[],&bytes[..200],tip0).unwrap(),RecoveryClass::Prepared);
 assert_eq!(classify_transaction(&at,&intent,&sb,&bytes[..200],tip0).unwrap(),RecoveryClass::SessionOnly);
 assert_eq!(classify_transaction(&at,&intent,&sb,&bytes,tip0).unwrap(),RecoveryClass::LocalComplete);
 assert_eq!(classify_transaction(&at,&intent,&sb,&bytes,tip1).unwrap(),RecoveryClass::Published);
 assert_eq!(classify_transaction(&at,&intent,&sb,&bytes[..399],tip0).unwrap(),RecoveryClass::Quarantine);
 assert_eq!(classify_transaction(&at,&intent,&[],&bytes,tip1).unwrap(),RecoveryClass::Quarantine);
 let mut wrong=intent.clone();wrong.signature[0]^=1;assert!(classify_transaction(&at,&wrong,&sb,&bytes,tip1).is_err());
 
 let sf:[u8;ANCHORED_WIDTH]=sb.as_slice().try_into().unwrap();let af:[u8;CUSTODY_WIDTH]=bytes[200..].try_into().unwrap();
 assert_eq!(encode_intent(&decode_intent(&encode_intent(&intent)).unwrap()),encode_intent(&intent));
 for stop in 0..=5{
 let sl=path(&format!("guard-s-{stop}"));let al=path(&format!("guard-a-{stop}"));let il=path(&format!("guard-i-{stop}"));std::fs::write(&al,&bytes[..200]).unwrap();
 let guard=IntentGuard::prepare(&sl,&al,&il,&at,tip0,0,sf,af,tip1,|m|authority.sign(m).to_bytes()).unwrap();
 let result=guard.commit_inner(|step|if step==stop{Err(bad())}else{Ok(())});assert_eq!(result.is_ok(),stop==5);
 let expected=match stop{0=>RecoveryClass::Prepared,1|2=>RecoveryClass::SessionOnly,_=>RecoveryClass::LocalComplete};
 assert_eq!(recover_intent(&sl,&al,&il,&at,tip0,0).unwrap(),expected);
 assert!(IntentGuard::prepare(&sl,&al,&il,&at,tip0,0,sf,af,tip1,|m|authority.sign(m).to_bytes()).is_err());
 if stop==5{assert_eq!(recover_intent(&sl,&al,&il,&at,tip1,1).unwrap(),RecoveryClass::Published);}
 OpenOptions::new().append(true).open(&il).unwrap().write_all(&[0]).unwrap();assert!(recover_intent(&sl,&al,&il,&at,tip0,0).is_err());
 for f in [sl,al,il]{std::fs::remove_file(f).unwrap();}
 }

 
 let ik=SigningKey::from_bytes(&[11;32]);let ikv=ik.verifying_key();
 let ib=encode_intent(&intent);
 let p0=pin_intents(&at,&ikv,&[],|m|ik.sign(m).to_bytes()).unwrap();
 let p1=pin_intents(&at,&ikv,&ib,|m|ik.sign(m).to_bytes()).unwrap();
 let recover=|s:&[u8],a:&[u8],i:&[u8],pin:&IntentPin,min,pubtip,pubmin|recover_anchored_intents(s,a,i,&at,&ikv,pin,min,pubtip,pubmin);
 assert_eq!(recover(&[],&bytes[..200],&ib,&p1,1,tip0,0).unwrap(),RecoveryClass::Prepared);
 assert_eq!(recover(&sb,&bytes,&ib,&p1,1,tip1,1).unwrap(),RecoveryClass::Published);
 assert!(recover(&[],&bytes[..200],&[],&p1,1,tip0,0).is_err());
 assert!(recover(&[],&bytes[..200],&[],&p0,1,tip0,0).is_err());
 assert_eq!(recover(&[],&bytes[..200],&[],&p0,0,tip0,0).unwrap(),RecoveryClass::Published);
 let mut corrupt=ib;corrupt[0]^=1;assert!(recover(&sb,&bytes,&corrupt,&p1,1,tip1,1).is_err());
 assert!(pin_intents(&at,&at.authority,&ib,|m|authority.sign(m).to_bytes()).is_err());
 let sl=path("anchored-guard-s");let al=path("anchored-guard-a");let il=path("anchored-guard-i");std::fs::write(&al,&bytes[..200]).unwrap();
 let guard=IntentGuard::prepare(&sl,&al,&il,&at,tip0,0,sf,af,tip1,|m|authority.sign(m).to_bytes()).unwrap();
 let actual=std::fs::read(&il).unwrap();let pin=pin_intents(&at,&ikv,&actual,|m|ik.sign(m).to_bytes()).unwrap();
 assert!(guard.anchored_commit(&at,&ikv,&pin,1).is_ok());
 for f in [sl,al,il]{std::fs::remove_file(f).unwrap();}

 
 let sl=path("facade-s");let al=path("facade-a");let il=path("facade-i");std::fs::write(&al,&bytes[..200]).unwrap();
 let sovereign=Sovereign::new(ArchiveTrust{observer:at.observer,authority:at.authority,trust:&t,anchor:at.anchor,custodian:at.custodian},ikv).unwrap();
 assert!(sovereign.prepare(&sl,&al,&il,&p1,1,tip0,0,sf,af,tip1,|m|authority.sign(m).to_bytes()).is_err());
 assert_eq!(std::fs::metadata(&il).unwrap().len(),0);
 let pending=sovereign.prepare(&sl,&al,&il,&p0,0,tip0,0,sf,af,tip1,|m|authority.sign(m).to_bytes()).unwrap();
 let pin=IntentPin{count:1,digest:hash(&std::fs::read(&il).unwrap()),signature:ik.sign(&pending.checkpoint_message().unwrap()).to_bytes()};
 assert!(pending.commit(&pin).is_ok());
 for f in [sl,al,il]{std::fs::remove_file(f).unwrap();}

 
 let root=SigningKey::from_bytes(&[12;32]);let rv=root.verifying_key();
 let genesis=decode_custody(&bytes[..200]).unwrap().remove(0);
 let c=sign_constitution(&at,&ikv,&rv,&genesis,&p0,|m|root.sign(m).to_bytes()).unwrap();let expected=constitution_digest(&at,&ikv,&rv,&c).unwrap();
 let trust_copy=||ArchiveTrust{observer:at.observer,authority:at.authority,trust:&t,anchor:at.anchor,custodian:at.custodian};
 assert!(Sovereign::from_constitution(trust_copy(),ikv,rv,&c,[0;32]).is_err());
 assert!(Sovereign::from_constitution(trust_copy(),ikv,at.authority,&c,expected).is_err());
 let mut altered=c.clone();altered.initial_custody[0]^=1;assert!(Sovereign::from_constitution(trust_copy(),ikv,rv,&altered,expected).is_err());
 let sovereign=Sovereign::from_constitution(trust_copy(),ikv,rv,&c,expected).unwrap();
 let sl=path("constitution-s");let al=path("constitution-a");let il=path("constitution-i");std::fs::write(&al,&bytes[..200]).unwrap();
 let pending=sovereign.prepare(&sl,&al,&il,&p0,0,tip0,0,sf,af,tip1,|m|authority.sign(m).to_bytes()).unwrap();
 let pin=IntentPin{count:1,digest:hash(&std::fs::read(&il).unwrap()),signature:ik.sign(&pending.checkpoint_message().unwrap()).to_bytes()};assert!(pending.commit(&pin).is_ok());
 for f in [sl,al,il]{std::fs::remove_file(f).unwrap();}

 
 let envelope=encode_constitution(&at,&ikv,&rv,&c,expected).unwrap();
 assert_eq!(envelope.len(),ENVELOPE_WIDTH);
 assert_eq!(ENVELOPE_WIDTH,659);
 let decoded=decode_constitution(&envelope,&at,&ikv,&rv,expected).unwrap();
 assert_eq!(encode_constitution(&at,&ikv,&rv,&decoded,expected).unwrap(),envelope);
 for offset in [0,9,10,10+CONSTITUTION_DOMAIN.len(),10+CONSTITUTION_DOMAIN.len()+32,10+CONSTITUTION_DOMAIN.len()+32+384,ENVELOPE_WIDTH-65,ENVELOPE_WIDTH-1]{
 let mut changed=envelope.clone();changed[offset]^=1;
 assert!(decode_constitution(&changed,&at,&ikv,&rv,expected).is_err());
 }
 assert!(decode_constitution(&envelope[..envelope.len()-1],&at,&ikv,&rv,expected).is_err());
 let mut excess=envelope.clone();excess.push(0);
 assert!(decode_constitution(&excess,&at,&ikv,&rv,expected).is_err());
 assert!(decode_constitution(&envelope,&at,&ikv,&rv,[0;32]).is_err());
 let ep=path("constitution-envelope");std::fs::write(&ep,&envelope).unwrap();
 let _reopened=Sovereign::reopen_constitution(&ep,trust_copy(),ikv,rv,expected).unwrap();
 assert_eq!(std::fs::read(&ep).unwrap(),envelope);
 std::fs::write(&ep,&excess).unwrap();
 assert!(Sovereign::reopen_constitution(&ep,trust_copy(),ikv,rv,expected).is_err());
 assert_eq!(std::fs::read(&ep).unwrap(),excess);
 std::fs::remove_file(ep).unwrap();

 
 let gd=path("provision-g218");std::fs::remove_file(&gd).unwrap();
 assert_eq!(inspect_genesis(&gd,&at,&ikv,&rv,expected,&p0).unwrap(),ProvisionState::Absent);
 provision_genesis(&gd,&at,&ikv,&rv,&c,expected,&genesis,&p0).unwrap();
 assert_eq!(inspect_genesis(&gd,&at,&ikv,&rv,expected,&p0).unwrap(),ProvisionState::GenesisReady);
 assert!(provision_genesis(&gd,&at,&ikv,&rv,&c,expected,&genesis,&p0).is_err());
 assert_eq!(std::fs::read(gd.join("constitution.bin")).unwrap(),envelope);
 let _reopen=Sovereign::reopen_constitution(&gd.join("constitution.bin"),trust_copy(),ikv,rv,expected).unwrap();
 std::fs::write(gd.join("constitution.bin"),&excess).unwrap();
 // Bounded read errors are also rejection, not permission to repair.
 assert!(matches!(inspect_genesis(&gd,&at,&ikv,&rv,expected,&p0),Ok(ProvisionState::Quarantine)|Err(_)));
 std::fs::remove_dir_all(&gd).unwrap();
 for stop in 0..5{
 let d=path(&format!("provision-stop-{stop}"));std::fs::remove_file(&d).unwrap();
 assert!(provision_inner(&d,&at,&ikv,&rv,&c,expected,&genesis,&p0,|i|if i==stop{Err(bad())}else{Ok(())}).is_err());
 assert_eq!(inspect_genesis(&d,&at,&ikv,&rv,expected,&p0).unwrap(),if stop==4{ProvisionState::GenesisReady}else{ProvisionState::Incomplete});
 assert!(provision_genesis(&d,&at,&ikv,&rv,&c,expected,&genesis,&p0).is_err());
 assert_eq!(std::fs::read_dir(&d).unwrap().count(),stop);
 std::fs::remove_dir_all(&d).unwrap();
 }

 
 let d=path("directory-g219");std::fs::remove_file(&d).unwrap();
 provision_genesis(&d,&at,&ikv,&rv,&c,expected,&genesis,&p0).unwrap();
 let opened=Directory::open(&d,trust_copy(),ikv,rv,expected,&p0,0,tip0,0).unwrap();
 let pending=opened.prepare(&p0,0,tip0,0,sf,af,tip1,|m|authority.sign(m).to_bytes()).unwrap();
 let pin=IntentPin{count:1,digest:hash(&std::fs::read(d.join("intents.bin")).unwrap()),signature:ik.sign(&pending.checkpoint_message().unwrap()).to_bytes()};
 pending.commit(&pin).unwrap();
 assert_eq!(opened.inspect(&pin,1,tip0,0).unwrap(),RecoveryClass::LocalComplete);
 assert!(Directory::open(&d,trust_copy(),ikv,rv,expected,&pin,1,tip0,0).is_err());
 assert!(Directory::open(&d,trust_copy(),ikv,rv,expected,&p0,0,tip0,0).is_err());
 assert!(Directory::open(&d,trust_copy(),ikv,rv,expected,&pin,1,tip1,1).is_ok());
 std::fs::write(d.join("extra"),[]).unwrap();assert!(opened.inspect(&pin,1,tip1,1).is_err());std::fs::remove_file(d.join("extra")).unwrap();
 std::fs::write(d.join("custody.bin"),&bytes[..200]).unwrap();assert_ne!(opened.inspect(&pin,1,tip1,1).ok(),Some(RecoveryClass::Published));
 std::fs::remove_dir_all(d).unwrap();

 
 let d=path("identity-g220");std::fs::remove_file(&d).unwrap();
 provision_genesis(&d,&at,&ikv,&rv,&c,expected,&genesis,&p0).unwrap();
 let opened=Directory::open(&d,trust_copy(),ikv,rv,expected,&p0,0,tip0,0).unwrap();
 let s=d.join("sessions.bin");let backup=d.join("backup");
 std::fs::rename(&s,&backup).unwrap();std::fs::write(&s,[]).unwrap();assert!(opened.inspect(&p0,0,tip0,0).is_err());
 std::fs::remove_file(&s).unwrap();std::fs::rename(&backup,&s).unwrap();
 let alias=d.with_extension("alias");std::fs::hard_link(&s,&alias).unwrap();
 assert!(opened.prepare(&p0,0,tip0,0,sf,af,tip1,|m|authority.sign(m).to_bytes()).is_err());std::fs::remove_file(alias).unwrap();
 let pending=opened.prepare(&p0,0,tip0,0,sf,af,tip1,|m|authority.sign(m).to_bytes()).unwrap();
 let pin=IntentPin{count:1,digest:hash(&std::fs::read(d.join("intents.bin")).unwrap()),signature:ik.sign(&pending.checkpoint_message().unwrap()).to_bytes()};
 std::fs::rename(&s,&backup).unwrap();std::fs::write(&s,[]).unwrap();
 assert!(pending.commit(&pin).is_err());assert_eq!(std::fs::metadata(&s).unwrap().len(),0);assert_eq!(std::fs::metadata(&backup).unwrap().len(),0);
 std::fs::remove_dir_all(d).unwrap();

 
 let d=path("namespace-g221");std::fs::remove_file(&d).unwrap();
 provision_genesis(&d,&at,&ikv,&rv,&c,expected,&genesis,&p0).unwrap();
 let opened=Directory::open(&d,trust_copy(),ikv,rv,expected,&p0,0,tip0,0).unwrap();
 let s=d.join("sessions.bin");let outside=d.with_extension("outside");std::fs::rename(&s,&outside).unwrap();
 std::os::unix::fs::symlink(&outside,&s).unwrap();
 assert!(open_child(&opened.identity.held[0],"sessions.bin",true).is_err());
 assert!(opened.inspect(&p0,0,tip0,0).is_err());std::fs::remove_file(&s).unwrap();std::fs::rename(&outside,&s).unwrap();
 let moved=d.with_extension("moved");std::fs::rename(&d,&moved).unwrap();
 provision_genesis(&d,&at,&ikv,&rv,&c,expected,&genesis,&p0).unwrap();
 assert!(opened.prepare(&p0,0,tip0,0,sf,af,tip1,|m|authority.sign(m).to_bytes()).is_err());
 assert_eq!(std::fs::metadata(d.join("intents.bin")).unwrap().len(),0);
 std::fs::remove_dir_all(&d).unwrap();std::fs::rename(&moved,&d).unwrap();
 let result=opened.prepare(&p0,0,tip0,0,sf,af,tip1,|m|{
 std::fs::rename(&d,&moved).unwrap();
 provision_genesis(&d,&at,&ikv,&rv,&c,expected,&genesis,&p0).unwrap();
 authority.sign(m).to_bytes()
 });
 assert!(result.is_err());
 assert_eq!(std::fs::metadata(d.join("intents.bin")).unwrap().len(),0);
 assert_eq!(std::fs::metadata(moved.join("intents.bin")).unwrap().len(),0);
 std::fs::remove_dir_all(d).unwrap();std::fs::remove_dir_all(moved).unwrap();

 
 for detached in [false,true]{
 let d=path(&format!("receipt-g222-{detached}"));std::fs::remove_file(&d).unwrap();
 provision_genesis(&d,&at,&ikv,&rv,&c,expected,&genesis,&p0).unwrap();
 let opened=Directory::open(&d,trust_copy(),ikv,rv,expected,&p0,0,tip0,0).unwrap();
 let pending=opened.prepare(&p0,0,tip0,0,sf,af,tip1,|m|authority.sign(m).to_bytes()).unwrap();
 let pin=IntentPin{count:1,digest:hash(&std::fs::read(d.join("intents.bin")).unwrap()),signature:ik.sign(&pending.checkpoint_message().unwrap()).to_bytes()};
 let moved=d.with_extension("moved");
 let receipt=pending.reconcile_inner(&pin,|stage|{
 if detached&&stage==4{std::fs::rename(&d,&moved).unwrap();provision_genesis(&d,&at,&ikv,&rv,&c,expected,&genesis,&p0).unwrap();}
 Ok(())
 }).unwrap();
 assert_eq!(receipt.disposition,if detached{WriteDisposition::DetachedQuarantine}else{WriteDisposition::LocalComplete});
 assert_eq!(receipt.observed[0],Some(hash(&sb)));assert_eq!(receipt.observed[1],Some(hash(&bytes)));
 assert_eq!(receipt.sync_completed,!detached);

 assert_eq!(receipt.sync_bits,3);
 let rp=path(&format!("signed-receipt-{detached}"));
 let zero=ReceiptHead{count:0,tip:[0;32]};
 let h=retain_receipt(&rp,&at,expected,&zero,&receipt,|m|observer.sign(m).to_bytes()).unwrap();
 assert_eq!(inspect_receipts(&rp,&at,expected,&h).unwrap(),h);
 assert!(retain_receipt(&rp,&at,expected,&h,&receipt,|m|observer.sign(m).to_bytes()).is_err());
 assert!(inspect_receipts(&rp,&at,expected,&zero).is_err());
 let raw=std::fs::read(&rp).unwrap();assert_eq!(raw.len(),RECEIPT_WIDTH);
 let mut corrupt=raw.clone();corrupt[450]^=1;std::fs::write(&rp,&corrupt).unwrap();assert!(inspect_receipts(&rp,&at,expected,&h).is_err());
 std::fs::write(&rp,[]).unwrap();assert!(inspect_receipts(&rp,&at,expected,&h).is_err());
 std::fs::remove_file(rp).unwrap();

 if detached{assert_eq!(std::fs::metadata(d.join("sessions.bin")).unwrap().len(),0);std::fs::remove_dir_all(moved).unwrap();}
 std::fs::remove_dir_all(d).unwrap();
 }

 
 let gd=path("mandatory-g225");std::fs::remove_file(&gd).unwrap();
 provision_genesis(&gd,&at,&ikv,&rv,&c,expected,&genesis,&p0).unwrap();
 let rp=path("mandatory-receipts");let zero=ReceiptHead{count:0,tip:[0;32]};
 let admitted=ReconciledDirectory::open(&gd,&rp,trust_copy(),ikv,rv,expected,&p0,0,tip0,0,&zero).unwrap();
 let pending=admitted.prepare(&p0,0,tip0,0,&zero,sf,af,tip1,|m|authority.sign(m).to_bytes()).unwrap();
 let ib=std::fs::read(gd.join("intents.bin")).unwrap();
 let pin=IntentPin{count:1,digest:hash(&ib),signature:ik.sign(&pending.checkpoint_message().unwrap()).to_bytes()};
 let receipt=pending.reconcile_commit(&pin).unwrap();
 assert!(ReconciledDirectory::open(&gd,&rp,trust_copy(),ikv,rv,expected,&pin,1,tip1,1,&zero).is_err());
 let h=retain_receipt(&rp,&at,expected,&zero,&receipt,|m|observer.sign(m).to_bytes()).unwrap();
 assert!(ReconciledDirectory::open(&gd,&rp,trust_copy(),ikv,rv,expected,&pin,1,tip1,1,&h).is_ok());
 let raw=std::fs::read(&rp).unwrap();
 assert!(receipt_admission(&at,expected,&raw,&ib,&h).is_ok());
 let mut changed=ib.clone();changed[0]^=1;assert!(receipt_admission(&at,expected,&raw,&changed,&h).is_err());
 let mut quarantined=receipt.clone();quarantined.disposition=WriteDisposition::DetachedQuarantine;
 let qp=path("mandatory-quarantine");let qh=retain_receipt(&qp,&at,expected,&zero,&quarantined,|m|observer.sign(m).to_bytes()).unwrap();
 assert!(ReconciledDirectory::open(&gd,&qp,trust_copy(),ikv,rv,expected,&pin,1,tip1,1,&qh).is_err());
 std::fs::remove_file(qp).unwrap();std::fs::remove_file(rp).unwrap();std::fs::remove_dir_all(gd).unwrap();

 
 let gd=path("lease-g226");std::fs::remove_file(&gd).unwrap();
 provision_genesis(&gd,&at,&ikv,&rv,&c,expected,&genesis,&p0).unwrap();
 let rp=path("lease-receipts");let zero=ReceiptHead{count:0,tip:[0;32]};
 let admitted=ReconciledDirectory::open(&gd,&rp,trust_copy(),ikv,rv,expected,&p0,0,tip0,0,&zero).unwrap();
 assert!(admitted.prepare(&p0,0,tip0,0,&zero,sf,af,tip1,|m|{
 std::fs::write(&rp,[1]).unwrap();authority.sign(m).to_bytes()
 }).is_err());
 assert_eq!(std::fs::metadata(gd.join("intents.bin")).unwrap().len(),0);
 std::fs::write(&rp,[]).unwrap();
 let pending=admitted.prepare(&p0,0,tip0,0,&zero,sf,af,tip1,|m|authority.sign(m).to_bytes()).unwrap();
 let competing=OpenOptions::new().read(true).write(true).open(&rp).unwrap();assert!(competing.try_lock().is_err());
 let ib=std::fs::read(gd.join("intents.bin")).unwrap();
 let pin=IntentPin{count:1,digest:hash(&ib),signature:ik.sign(&pending.checkpoint_message().unwrap()).to_bytes()};
 std::fs::write(&rp,[2]).unwrap();
 let receipt=pending.reconcile_commit(&pin).unwrap();assert_eq!(receipt.disposition,WriteDisposition::RetainedQuarantine);
 assert_eq!(receipt.sync_bits,0);assert_eq!(std::fs::metadata(gd.join("sessions.bin")).unwrap().len(),0);
 assert!(competing.try_lock().is_ok());drop(competing);
 std::fs::remove_file(rp).unwrap();std::fs::remove_dir_all(gd).unwrap();

 
 for wrong_signer in [false,true]{
 let gd=path(&format!("unified-g227-{wrong_signer}"));std::fs::remove_file(&gd).unwrap();
 provision_genesis(&gd,&at,&ikv,&rv,&c,expected,&genesis,&p0).unwrap();
 let rp=path(&format!("unified-receipts-{wrong_signer}"));let zero=ReceiptHead{count:0,tip:[0;32]};
 let admitted=ReconciledDirectory::open(&gd,&rp,trust_copy(),ikv,rv,expected,&p0,0,tip0,0,&zero).unwrap();
 let pending=admitted.prepare(&p0,0,tip0,0,&zero,sf,af,tip1,|m|authority.sign(m).to_bytes()).unwrap();
 let ib=std::fs::read(gd.join("intents.bin")).unwrap();
 let pin=IntentPin{count:1,digest:hash(&ib),signature:ik.sign(&pending.checkpoint_message().unwrap()).to_bytes()};
 let result=pending.commit_and_retain(&pin,|m|{
 let f=File::open(&rp).unwrap();assert!(f.try_lock_shared().is_err());
 if wrong_signer{authority.sign(m).to_bytes()}else{observer.sign(m).to_bytes()}
 }).unwrap();
 match result{
 RetentionOutcome::Retained{receipt,head}=>{assert!(!wrong_signer);assert_eq!(receipt.disposition,WriteDisposition::LocalComplete);assert_eq!(inspect_receipts(&rp,&at,expected,&head).unwrap(),head);assert!(ReconciledDirectory::open(&gd,&rp,trust_copy(),ikv,rv,expected,&pin,1,tip1,1,&head).is_ok());}
 RetentionOutcome::Unretained{receipt}=>{assert!(wrong_signer);assert_eq!(receipt.disposition,WriteDisposition::LocalComplete);assert_eq!(std::fs::metadata(&rp).unwrap().len(),0);assert!(ReconciledDirectory::open(&gd,&rp,trust_copy(),ikv,rv,expected,&pin,1,tip1,1,&zero).is_err());}
 }
 std::fs::remove_file(rp).unwrap();std::fs::remove_dir_all(gd).unwrap();
 }

 
 let gd=path("restart-g228");std::fs::remove_file(&gd).unwrap();
 provision_genesis(&gd,&at,&ikv,&rv,&c,expected,&genesis,&p0).unwrap();
 let rp=path("restart-receipts");let zero=ReceiptHead{count:0,tip:[0;32]};
 let admitted=ReconciledDirectory::open(&gd,&rp,trust_copy(),ikv,rv,expected,&p0,0,tip0,0,&zero).unwrap();
 let pending=admitted.prepare(&p0,0,tip0,0,&zero,sf,af,tip1,|m|authority.sign(m).to_bytes()).unwrap();
 let ib=std::fs::read(gd.join("intents.bin")).unwrap();
 let pin=IntentPin{count:1,digest:hash(&ib),signature:ik.sign(&pending.checkpoint_message().unwrap()).to_bytes()};
 let receipt=pending.reconcile_commit(&pin).unwrap();
 let inspect=|h:&ReceiptHead|inspect_restart(&gd,&rp,&at,&ikv,&rv,expected,&pin,1,tip1,1,h).unwrap();
 assert_eq!(inspect(&zero).disposition,RestartDisposition::MissingReceipt);
 let head=retain_receipt(&rp,&at,expected,&zero,&receipt,|m|observer.sign(m).to_bytes()).unwrap();
 let raw=std::fs::read(&rp).unwrap();
 assert_eq!(inspect(&zero).disposition,RestartDisposition::UnacknowledgedReceipt);
 assert_eq!(inspect(&head).disposition,RestartDisposition::Authenticated);
 for len in 1..RECEIPT_WIDTH{assert_eq!(classify_receipt_restart(&at,expected,&raw[..len],&ib,&zero,RecoveryClass::Published).unwrap().disposition,RestartDisposition::PartialReceipt);}
 std::fs::write(&rp,&raw[..307]).unwrap();let r=inspect(&zero);assert_eq!(r.disposition,RestartDisposition::PartialReceipt);assert_eq!(r.trailing_bytes,307);assert_eq!(std::fs::read(&rp).unwrap(),raw[..307]);
 assert_eq!(inspect(&head).disposition,RestartDisposition::Inconsistent);
 let mut corrupt=raw.clone();corrupt[450]^=1;std::fs::write(&rp,&corrupt).unwrap();assert_eq!(inspect(&zero).disposition,RestartDisposition::Inconsistent);
 std::fs::write(&rp,[]).unwrap();let mut quarantine=receipt.clone();quarantine.disposition=WriteDisposition::DetachedQuarantine;
 let qh=retain_receipt(&rp,&at,expected,&zero,&quarantine,|m|observer.sign(m).to_bytes()).unwrap();
 assert_eq!(inspect(&qh).disposition,RestartDisposition::Quarantined);
 std::fs::remove_file(rp).unwrap();std::fs::remove_dir_all(gd).unwrap();

 
 // Parent retains the exact expected checkpoint BEFORE the child starts.
 for stage in [8u8,2,4,5,6,7]{
 let base=path(&format!("kill-g229-{stage}"));std::fs::remove_file(&base).unwrap();std::fs::create_dir(&base).unwrap();
 let gd=base.join("lineage");let rp=base.join("receipts");
 provision_genesis(&gd,&at,&ikv,&rv,&c,expected,&genesis,&p0).unwrap();
 std::fs::write(&rp,[]).unwrap();std::fs::write(base.join("session-frame"),sf).unwrap();std::fs::write(base.join("custody-frame"),af).unwrap();
 let predicted=pin_intents(&at,&ikv,&encode_intent(&intent),|m|ik.sign(m).to_bytes()).unwrap();
 let cp=RestartCheckpoint{intent:predicted,published:tip0,published_minimum:0,receipt:ReceiptHead{count:0,tip:[0;32]}};
 let checkpoint=sign_restart_checkpoint(&at,&ikv,&rv,expected,&cp,|m|root.sign(m).to_bytes()).unwrap();let checkpoint_hash=hash(&checkpoint);
 create_once(&base.join("checkpoint"),&checkpoint).unwrap();File::open(&base).unwrap().sync_all().unwrap();
 let mut child=std::process::Command::new(std::env::current_exe().unwrap()).args(["--exact","internal::tests::termination_child","--nocapture"]).env("QUARTZ_G229_CASE",&base).env("QUARTZ_G229_STAGE",stage.to_string()).spawn().unwrap();
 let deadline=std::time::Instant::now()+std::time::Duration::from_secs(30);
 loop{
 if base.join("ready").exists(){break}
 if let Some(status)=child.try_wait().unwrap(){panic!("child exited before boundary: {status}")}
 if std::time::Instant::now()>=deadline{let _=child.kill();let _=child.wait();panic!("child boundary timeout")}
 std::thread::sleep(std::time::Duration::from_millis(10));
 }
 child.kill().unwrap();let status=child.wait().unwrap();
 use std::os::unix::process::ExitStatusExt;
 assert_eq!(status.signal(),Some(9));
 let ib=std::fs::read(gd.join("intents.bin")).unwrap();
 assert_eq!(ib,encode_intent(&intent));
 let before=[std::fs::read(gd.join("sessions.bin")).unwrap(),std::fs::read(gd.join("custody.bin")).unwrap(),ib,std::fs::read(&rp).unwrap()];
 assert_eq!(before[0].len(),if stage==8{0}else{257});
 assert_eq!(before[1].len(),if stage==8||stage==2{200}else{400});
 assert_eq!(before[3].len(),if stage==8||stage==2||stage==4{0}else{614});
 let persisted=std::fs::read(base.join("checkpoint")).unwrap();assert_eq!(persisted,checkpoint);
 let report=inspect_checkpoint_restart(&gd,&rp,&at,&ikv,&rv,expected,&persisted,checkpoint_hash).unwrap();

 let wp=EndorsementPin{epoch:1,predecessor:[0;32],checkpoint:checkpoint_hash};
 let messages=endorsement_messages(&at,&ikv,&rv,expected,&wp,&persisted).unwrap();
 let sigs=std::array::from_fn(|i|k[i].sign(&messages[i]).to_bytes());
 let endorsed=assemble_endorsement(&at,&ikv,&rv,expected,&wp,&persisted,sigs).unwrap();
 assert_eq!(endorsed.len(),ENDORSEMENT_WIDTH);
 assert_eq!(verify_endorsement(&at,&ikv,&rv,expected,&wp,&persisted,&endorsed).unwrap(),hash(&endorsed));
 assert_eq!(inspect_endorsed_restart(&gd,&rp,&at,&ikv,&rv,expected,&wp,&persisted,&endorsed).unwrap().disposition,report.disposition);
 if stage==7{
 for i in 0..3{
 let mut missing=sigs;missing[i]=[0;64];assert!(assemble_endorsement(&at,&ikv,&rv,expected,&wp,&persisted,missing).is_err());
 let mut duplicate=sigs;duplicate[i]=sigs[(i+1)%3];assert!(assemble_endorsement(&at,&ikv,&rv,expected,&wp,&persisted,duplicate).is_err());
 }
 let successor=EndorsementPin{epoch:2,predecessor:hash(&endorsed),checkpoint:checkpoint_hash};
 assert!(verify_endorsement(&at,&ikv,&rv,expected,&successor,&persisted,&endorsed).is_err());
 let altered=endorsement_messages(&at,&ikv,&rv,expected,&successor,&persisted).unwrap();
 let mut split=sigs;split[0]=k[0].sign(&altered[0]).to_bytes();
 assert!(assemble_endorsement(&at,&ikv,&rv,expected,&successor,&persisted,split).is_err());
 assert!(verify_endorsement(&at,&ikv,&rv,expected,&wp,&persisted,&endorsed[..303]).is_err());
 assert!(verify_endorsement(&at,&ikv,&rv,[0xA5;32],&wp,&persisted,&endorsed).is_err());
 let wrong=EndorsementPin{epoch:1,predecessor:[1;32],checkpoint:checkpoint_hash};
 assert!(endorsement_messages(&at,&ikv,&rv,expected,&wrong,&persisted).is_err());

 let ep=base.join("endorsement-ledger");create_once(&ep,&[]).unwrap();
 let eh0=EndorsementHead{epoch:0,tip:[0;32]};
 let eh1=retain_endorsement(&ep,&at,&ikv,&rv,expected,&eh0,&persisted,&endorsed).unwrap();
 assert_eq!(eh1.epoch,1);assert_eq!(eh1.tip,hash(&endorsed));
 assert_eq!(inspect_endorsement_ledger(&ep,&at,&ikv,&rv,expected,&eh1).unwrap(),eh1);
 assert!(retain_endorsement(&ep,&at,&ikv,&rv,expected,&eh1,&persisted,&endorsed).is_err());
 let successor=EndorsementPin{epoch:2,predecessor:eh1.tip,checkpoint:checkpoint_hash};
 let messages=endorsement_messages(&at,&ikv,&rv,expected,&successor,&persisted).unwrap();
 let e2=assemble_endorsement(&at,&ikv,&rv,expected,&successor,&persisted,std::array::from_fn(|i|k[i].sign(&messages[i]).to_bytes())).unwrap();
 assert!(retain_endorsement(&ep,&at,&ikv,&rv,expected,&eh0,&persisted,&e2).is_err());
 let eh2=retain_endorsement(&ep,&at,&ikv,&rv,expected,&eh1,&persisted,&e2).unwrap();
 assert_eq!(eh2.epoch,2);assert_eq!(inspect_endorsement_ledger(&ep,&at,&ikv,&rv,expected,&eh2).unwrap(),eh2);
 let full=std::fs::read(&ep).unwrap();assert_eq!(full.len(),2*ENDORSEMENT_RECORD_WIDTH);
 assert!(inspect_endorsement_ledger(&ep,&at,&ikv,&rv,expected,&eh1).is_err());
 let mut broken=full.clone();broken[CHECKPOINT_WIDTH+112]^=1;std::fs::write(&ep,&broken).unwrap();assert!(inspect_endorsement_ledger(&ep,&at,&ikv,&rv,expected,&eh2).is_err());
 std::fs::write(&ep,&full[..ENDORSEMENT_RECORD_WIDTH]).unwrap();assert!(inspect_endorsement_ledger(&ep,&at,&ikv,&rv,expected,&eh2).is_err());
 std::fs::write(&ep,&full[..full.len()-1]).unwrap();assert!(inspect_endorsement_ledger(&ep,&at,&ikv,&rv,expected,&eh2).is_err());
 std::fs::write(&ep,&full).unwrap();assert_eq!(inspect_endorsement_ledger(&ep,&at,&ikv,&rv,expected,&eh2).unwrap(),eh2);assert_eq!(std::fs::read(&ep).unwrap(),full);

 let constit=std::fs::read(gd.join("constitution.bin")).unwrap();
 let evidence=InheritanceEvidence{constitution:&constit,sessions:&before[0],custody:&before[1],intents:&before[2],receipts:&before[3]};
 assert_eq!(inspect_inherited_endorsements(&ep,&at,&ikv,&rv,expected,&eh2,&evidence).unwrap(),eh2);
 let advanced=RestartCheckpoint{intent:pin_intents(&at,&ikv,&before[2],|m|ik.sign(m).to_bytes()).unwrap(),published:tip1,published_minimum:1,receipt:replay_receipts(&at,expected,&before[3]).unwrap()};
 let advanced_raw=sign_restart_checkpoint(&at,&ikv,&rv,expected,&advanced,|m|root.sign(m).to_bytes()).unwrap();
 let make=|epoch,predecessor,raw:&[u8]|{let pin=EndorsementPin{epoch,predecessor,checkpoint:hash(raw)};let m=endorsement_messages(&at,&ikv,&rv,expected,&pin,raw).unwrap();assemble_endorsement(&at,&ikv,&rv,expected,&pin,raw,std::array::from_fn(|i|k[i].sign(&m[i]).to_bytes())).unwrap()};
 let e3=make(3,eh2.tip,&advanced_raw);
 let eh3=retain_inherited_endorsement(&ep,&at,&ikv,&rv,expected,&eh2,&evidence,&advanced_raw,&e3).unwrap();
 assert_eq!(eh3.epoch,3);
 let rolled=make(4,eh3.tip,&persisted);
 assert!(retain_inherited_endorsement(&ep,&at,&ikv,&rv,expected,&eh3,&evidence,&persisted,&rolled).is_err());
 let stale=RestartCheckpoint{intent:pin_intents(&at,&ikv,&[],|m|ik.sign(m).to_bytes()).unwrap(),published:tip0,published_minimum:0,receipt:ReceiptHead{count:0,tip:[0;32]}};
 let stale_raw=sign_restart_checkpoint(&at,&ikv,&rv,expected,&stale,|m|root.sign(m).to_bytes()).unwrap();let e4=make(4,eh3.tip,&stale_raw);
 assert!(retain_inherited_endorsement(&ep,&at,&ikv,&rv,expected,&eh3,&evidence,&stale_raw,&e4).is_err());
 let mut divergent=advanced_raw.clone();divergent[48]^=1;
 let digest:Hash=divergent[48..80].try_into().unwrap();
 let alternative=RestartCheckpoint{intent:IntentPin{count:1,digest,signature:ik.sign(&intent_anchor_message(&at,&ikv,1,digest).unwrap()).to_bytes()},published:tip1,published_minimum:1,receipt:replay_receipts(&at,expected,&before[3]).unwrap()};
 let alt=sign_restart_checkpoint(&at,&ikv,&rv,expected,&alternative,|m|root.sign(m).to_bytes()).unwrap();let ae=make(4,eh3.tip,&alt);
 assert!(retain_inherited_endorsement(&ep,&at,&ikv,&rv,expected,&eh3,&evidence,&alt,&ae).is_err());
 assert_eq!(inspect_inherited_endorsements(&ep,&at,&ikv,&rv,expected,&eh3,&evidence).unwrap(),eh3);

 assert_eq!(inspect_owned_endorsements(&gd,&rp,&ep,&at,&ikv,&rv,expected,&eh3).unwrap(),eh3);
 let e4=make(4,eh3.tip,&advanced_raw);
 let raw=std::fs::read(&ep).unwrap();
 // Mutation bypassing advisory locks must fail before append.
 assert!(retain_owned_inner(&gd,&rp,&ep,&at,&ikv,&rv,expected,&eh3,&advanced_raw,&e4,||{
 let competing=OpenOptions::new().read(true).write(true).open(&rp)?;assert!(competing.try_lock().is_err());
 std::fs::write(&rp,[0])?;Ok(())
 }).is_err());
 assert_eq!(std::fs::read(&ep).unwrap(),raw);std::fs::write(&rp,&before[3]).unwrap();
 // Replaced receipt namespace must fail even with identical bytes.
 let moved=base.join("receipts-moved");
 assert!(retain_owned_inner(&gd,&rp,&ep,&at,&ikv,&rv,expected,&eh3,&advanced_raw,&e4,||{
 std::fs::rename(&rp,&moved)?;std::fs::write(&rp,&before[3])?;Ok(())
 }).is_err());
 assert_eq!(std::fs::read(&ep).unwrap(),raw);std::fs::remove_file(&rp).unwrap();std::fs::rename(&moved,&rp).unwrap();
 assert!(inspect_owned_endorsements(&gd,&rp,&rp,&at,&ikv,&rv,expected,&eh3).is_err());
 let eh4=retain_owned_endorsement(&gd,&rp,&ep,&at,&ikv,&rv,expected,&eh3,&advanced_raw,&e4).unwrap();
 assert_eq!(eh4.epoch,4);assert_eq!(inspect_owned_endorsements(&gd,&rp,&ep,&at,&ikv,&rv,expected,&eh4).unwrap(),eh4);

 let e5=make(5,eh4.tip,&advanced_raw);
 let baseline=std::fs::read(&ep).unwrap();
 for mode in 0..6{
 let out=reconcile_endorsement_inner(&gd,&rp,&ep,&at,&ikv,&rv,expected,&eh4,&advanced_raw,&e5,|stage|{
 if mode==0&&stage==0||mode==2&&stage==1||mode==3&&stage==2{return Err(bad())}
 if mode==4&&stage==2{std::fs::write(&rp,[0])?;}
 if mode==5&&stage==2{std::fs::rename(&ep,base.join("endorsement-detached"))?;std::fs::write(&ep,&baseline)?;}
 Ok(())
 },|f,r|{if mode==1{f.write_all(&r[..296])?;Err(bad())}else{f.write_all(r)}}).unwrap();
 let want=match mode{0=>EndorsementDisposition::Unchanged,1=>EndorsementDisposition::Partial,2|3=>EndorsementDisposition::CompleteUnconfirmed,4=>EndorsementDisposition::Conflicting,_=>EndorsementDisposition::Detached};
 assert_eq!(out.disposition,want);assert_eq!(out.synchronized,mode>=3);
 assert_eq!(out.observed_bytes,Some(baseline.len()+match mode{0=>0,1=>296,_=>592}));
 if mode==5{std::fs::remove_file(&ep).unwrap();std::fs::rename(base.join("endorsement-detached"),&ep).unwrap();}
 // Test fixture restoration only, never a production recovery operation.
 std::fs::write(&ep,&baseline).unwrap();std::fs::write(&rp,&before[3]).unwrap();
 }
 let result=reconcile_owned_endorsement(&gd,&rp,&ep,&at,&ikv,&rv,expected,&eh4,&advanced_raw,&e5).unwrap();
 assert_eq!(result.disposition,EndorsementDisposition::Retained);assert!(result.synchronized);
 assert_eq!(inspect_owned_endorsements(&gd,&rp,&ep,&at,&ikv,&rv,expected,&result.candidate).unwrap(),result.candidate);
 assert!(reconcile_owned_endorsement(&gd,&rp,&ep,&at,&ikv,&rv,expected,&eh4,&advanced_raw,&e5).is_err());

 let ah0=AttemptHead{count:0,tip:[0;32]};
 let apath=base.join("attempts");create_once(&apath,&[]).unwrap();
 let h5=result.candidate.clone();let e6=make(6,h5.tip,&advanced_raw);
 let mut record=advanced_raw.clone();record.extend(&e6);
 let p6=AttemptPin{prior:h5.clone(),candidate:EndorsementHead{epoch:6,tip:hash(&e6)},record:hash(&record)};
 let sig=root.sign(&attempt_signing_message(expected,&ah0,&p6).unwrap()).to_bytes();
 let before6=std::fs::read(&ep).unwrap();
 assert!(reconcile_registered_endorsement(&gd,&rp,&ep,&apath,&at,&ikv,&rv,expected,&h5,&ah0,&advanced_raw,&e6,[0;64]).is_err());
 assert_eq!(std::fs::read(&apath).unwrap().len(),0);
 let attempt=registered_inner(&gd,&rp,&ep,&apath,&at,&ikv,&rv,expected,&h5,&ah0,&advanced_raw,&e6,sig,|stage|if stage==0{Err(bad())}else{Ok(())},|f,r|f.write_all(r)).unwrap();
 assert_eq!(attempt.observation.disposition,EndorsementDisposition::Unchanged);
 assert_eq!(attempt.attempt.count,1);assert_eq!(std::fs::read(&apath).unwrap().len(),ATTEMPT_WIDTH);
 assert_eq!(std::fs::read(&ep).unwrap(),before6);
 assert_eq!(inspect_attempts(&apath,&at,&ikv,&rv,expected,&attempt.attempt).unwrap(),attempt.attempt);
 assert!(reconcile_registered_endorsement(&gd,&rp,&ep,&apath,&at,&ikv,&rv,expected,&h5,&ah0,&advanced_raw,&e6,sig).is_err());
 let fresh=root.sign(&attempt_signing_message(expected,&attempt.attempt,&p6).unwrap()).to_bytes();
 assert!(reconcile_registered_endorsement(&gd,&rp,&ep,&apath,&at,&ikv,&rv,expected,&h5,&attempt.attempt,&advanced_raw,&e6,fresh).is_err());
 // Separate fixture: successful consumption and next sequential attempt.
 let okpath=base.join("attempts-success");create_once(&okpath,&[]).unwrap();
 let ok=reconcile_registered_endorsement(&gd,&rp,&ep,&okpath,&at,&ikv,&rv,expected,&h5,&ah0,&advanced_raw,&e6,sig).unwrap();
 assert_eq!(ok.observation.disposition,EndorsementDisposition::Retained);
 let h6=ok.observation.candidate.clone();let e7=make(7,h6.tip,&advanced_raw);
 let mut r7=advanced_raw.clone();r7.extend(&e7);
 let p7=AttemptPin{prior:h6.clone(),candidate:EndorsementHead{epoch:7,tip:hash(&e7)},record:hash(&r7)};
 let sig7=root.sign(&attempt_signing_message(expected,&ok.attempt,&p7).unwrap()).to_bytes();
 let ok2=reconcile_registered_endorsement(&gd,&rp,&ep,&okpath,&at,&ikv,&rv,expected,&h6,&ok.attempt,&advanced_raw,&e7,sig7).unwrap();
 assert_eq!(ok2.observation.disposition,EndorsementDisposition::Retained);assert_eq!(ok2.attempt.count,2);
 assert_eq!(inspect_attempts(&okpath,&at,&ikv,&rv,expected,&ok2.attempt).unwrap(),ok2.attempt);

 // Fresh test namespace bound to specific persistent objects before use.
 let bp=base.join("attempts-bound");create_once(&bp,&[]).unwrap();
 let h7=ok2.observation.candidate.clone();let e8=make(8,h7.tip,&advanced_raw);
 let mut r8=advanced_raw.clone();r8.extend(&e8);
 let p8=AttemptPin{prior:h7.clone(),candidate:EndorsementHead{epoch:8,tip:hash(&e8)},record:hash(&r8)};
 let b=capture_registry_binding(&gd,&rp,&ep,&bp,&at,&ikv,&rv,expected,[0x39;32],&h7).unwrap();
 let manifest=assemble_registry_binding(&at,&ikv,&rv,expected,&b,root.sign(&registry_signing_message(expected,&b).unwrap()).to_bytes()).unwrap();
 let fixed=hash(&manifest);let sig8=root.sign(&attempt_signing_message(expected,&ah0,&p8).unwrap()).to_bytes();
 let original=std::fs::read(&ep).unwrap();
 let consumed=bound_inner(&gd,&rp,&ep,&bp,&at,&ikv,&rv,expected,&manifest,fixed,&h7,&ah0,&advanced_raw,&e8,sig8,|stage|if stage==0{Err(bad())}else{Ok(())},|f,r|f.write_all(r)).unwrap();
 assert_eq!(consumed.observation.disposition,EndorsementDisposition::Unchanged);
 let retained=std::fs::read(&bp).unwrap();

 let wp=RegistryWitnessPin{binding:fixed,attempt:consumed.attempt.clone(),endorsement:h7.clone(),epoch:1,predecessor:[0;32]};
 let wm=registry_witness_messages(&at,&ikv,&rv,expected,&manifest,&wp).unwrap();
 let ws=std::array::from_fn(|i|k[i].sign(&wm[i]).to_bytes());
 let wr=assemble_registry_witness(&at,&ikv,&rv,expected,&manifest,&wp,ws).unwrap();
 let wh=hash(&wr);
 assert_eq!(wr.len(),REGISTRY_WITNESS_WIDTH);
 assert!(inspect_witnessed_registry(&gd,&rp,&ep,&bp,&at,&ikv,&rv,expected,&manifest,&wp,&wr,wh).unwrap());
 for i in 0..3{let mut duplicate=ws;duplicate[i]=ws[(i+1)%3];assert!(assemble_registry_witness(&at,&ikv,&rv,expected,&manifest,&wp,duplicate).is_err());}
 let stale=RegistryWitnessPin{attempt:ah0.clone(),..wp.clone()};
 let sm=registry_witness_messages(&at,&ikv,&rv,expected,&manifest,&stale).unwrap();
 let mut diverge=ws;diverge[0]=k[0].sign(&sm[0]).to_bytes();
 assert!(assemble_registry_witness(&at,&ikv,&rv,expected,&manifest,&wp,diverge).is_err());
 let sr=assemble_registry_witness(&at,&ikv,&rv,expected,&manifest,&stale,std::array::from_fn(|i|k[i].sign(&sm[i]).to_bytes())).unwrap();
 assert!(verify_registry_witness(&at,&ikv,&rv,expected,&manifest,&stale,&sr,wh).is_err());
 assert!(inspect_witnessed_registry(&gd,&rp,&ep,&bp,&at,&ikv,&rv,expected,&manifest,&stale,&sr,hash(&sr)).is_err());
 assert!(verify_registry_witness(&at,&ikv,&rv,[0x42;32],&manifest,&wp,&wr,wh).is_err());
 println!("G241 registry witnesses: pending consumed attempt authenticated; duplicate, divergent, stale and foreign context rejected");

 // Truncation against a fixed retained attempt highwater.
 std::fs::write(&bp,[]).unwrap();assert!(inspect_attempts(&bp,&at,&ikv,&rv,expected,&consumed.attempt).is_err());
 std::fs::write(&bp,&retained).unwrap();
 // Replacement with identical bytes cannot restore authority.
 let oldbp=base.join("attempts-bound-old");std::fs::rename(&bp,&oldbp).unwrap();create_once(&bp,&[]).unwrap();
 assert!(reconcile_bound_endorsement(&gd,&rp,&ep,&bp,&at,&ikv,&rv,expected,&manifest,fixed,&h7,&ah0,&advanced_raw,&e8,sig8).is_err());
 let replacement=capture_registry_binding(&gd,&rp,&ep,&bp,&at,&ikv,&rv,expected,[0x39;32],&h7).unwrap();
 let new_manifest=assemble_registry_binding(&at,&ikv,&rv,expected,&replacement,root.sign(&registry_signing_message(expected,&replacement).unwrap()).to_bytes()).unwrap();
 assert!(reconcile_bound_endorsement(&gd,&rp,&ep,&bp,&at,&ikv,&rv,expected,&new_manifest,fixed,&h7,&ah0,&advanced_raw,&e8,sig8).is_err());
 assert_eq!(std::fs::read(&ep).unwrap(),original);
 // Negative control: replacing BOTH trusted manifest and attempt highwater permits new enrollment.
 let control=reconcile_bound_endorsement(&gd,&rp,&ep,&bp,&at,&ikv,&rv,expected,&new_manifest,hash(&new_manifest),&h7,&ah0,&advanced_raw,&e8,sig8).unwrap();
 assert_eq!(control.observation.disposition,EndorsementDisposition::Retained);

 let np=base.join("attempts-witnessed");create_once(&np,&[]).unwrap();
 let h8=control.observation.candidate.clone();let e9=make(9,h8.tip,&advanced_raw);
 let mut r9=advanced_raw.clone();r9.extend(&e9);
 let p9=AttemptPin{prior:h8.clone(),candidate:EndorsementHead{epoch:9,tip:hash(&e9)},record:hash(&r9)};
 let nb=capture_registry_binding(&gd,&rp,&ep,&np,&at,&ikv,&rv,expected,[0x42;32],&h8).unwrap();
 let nm=assemble_registry_binding(&at,&ikv,&rv,expected,&nb,root.sign(&registry_signing_message(expected,&nb).unwrap()).to_bytes()).unwrap();
 let wp9=RegistryWitnessPin{binding:hash(&nm),attempt:ah0.clone(),endorsement:h8.clone(),epoch:1,predecessor:[0;32]};
 let wm9=registry_witness_messages(&at,&ikv,&rv,expected,&nm,&wp9).unwrap();
 let w9=assemble_registry_witness(&at,&ikv,&rv,expected,&nm,&wp9,std::array::from_fn(|i|k[i].sign(&wm9[i]).to_bytes())).unwrap();
 let w9h=hash(&w9);
 let a9=root.sign(&witnessed_attempt_signing_message(expected,&ah0,&p9,wp9.binding,w9h).unwrap()).to_bytes();
 let wrong=root.sign(&witnessed_attempt_signing_message(expected,&ah0,&p9,fixed,w9h).unwrap()).to_bytes();
 let legacy=root.sign(&attempt_signing_message(expected,&ah0,&p9).unwrap()).to_bytes();
 for sig in [wrong,legacy]{assert!(reconcile_witnessed_endorsement(&gd,&rp,&ep,&np,&at,&ikv,&rv,expected,&nm,&wp9,&w9,w9h,&advanced_raw,&e9,sig).is_err());}
 assert!(reconcile_witnessed_endorsement(&gd,&rp,&ep,&np,&at,&ikv,&rv,expected,&nm,&wp9,&w9,[0;32],&advanced_raw,&e9,a9).is_err());
 assert!(std::fs::read(&np).unwrap().is_empty());
 assert!(!inspect_witnessed_attempts(&gd,&rp,&ep,&np,&at,&ikv,&rv,expected,&nm,&wp9,&w9,w9h).unwrap());
 let done=reconcile_witnessed_endorsement(&gd,&rp,&ep,&np,&at,&ikv,&rv,expected,&nm,&wp9,&w9,w9h,&advanced_raw,&e9,a9).unwrap();
 assert_eq!(done.observation.disposition,EndorsementDisposition::Retained);assert_eq!(std::fs::read(&np).unwrap().len(),WITNESSED_ATTEMPT_WIDTH);
 assert!(reconcile_witnessed_endorsement(&gd,&rp,&ep,&np,&at,&ikv,&rv,expected,&nm,&wp9,&w9,w9h,&advanced_raw,&e9,a9).is_err());
 let wp10=RegistryWitnessPin{binding:wp9.binding,attempt:done.attempt.clone(),endorsement:done.observation.candidate.clone(),epoch:2,predecessor:w9h};
 let m10=registry_witness_messages(&at,&ikv,&rv,expected,&nm,&wp10).unwrap();let w10=assemble_registry_witness(&at,&ikv,&rv,expected,&nm,&wp10,std::array::from_fn(|i|k[i].sign(&m10[i]).to_bytes())).unwrap();
 assert!(!inspect_witnessed_attempts(&gd,&rp,&ep,&np,&at,&ikv,&rv,expected,&nm,&wp10,&w10,hash(&w10)).unwrap());

 let xp=base.join("attempts-archived");create_once(&xp,&[]).unwrap();
 let h9=done.observation.candidate.clone();
 let xb=capture_registry_binding(&gd,&rp,&ep,&xp,&at,&ikv,&rv,expected,[0x43;32],&h9).unwrap();
 let xm=assemble_registry_binding(&at,&ikv,&rv,expected,&xb,root.sign(&registry_signing_message(expected,&xb).unwrap()).to_bytes()).unwrap();
 let xbind=hash(&xm);let mut xah=ah0.clone();let mut xeh=h9;let mut prev=[0;32];
 for epoch in 1..=2{
 let wp=RegistryWitnessPin{binding:xbind,attempt:xah.clone(),endorsement:xeh.clone(),epoch,predecessor:prev};
 let m=registry_witness_messages(&at,&ikv,&rv,expected,&xm,&wp).unwrap();
 let w=assemble_registry_witness(&at,&ikv,&rv,expected,&xm,&wp,std::array::from_fn(|i|k[i].sign(&m[i]).to_bytes())).unwrap();
 let wh=hash(&w);let e=make(xeh.epoch+1,xeh.tip,&advanced_raw);let mut r=advanced_raw.clone();r.extend(&e);
 let pin=AttemptPin{prior:xeh.clone(),candidate:EndorsementHead{epoch:xeh.epoch+1,tip:hash(&e)},record:hash(&r)};
 let sig=root.sign(&witnessed_attempt_signing_message(expected,&xah,&pin,xbind,wh).unwrap()).to_bytes();
 if epoch==2{
 let wrong=RegistryWitnessPin{predecessor:[0x55;32],..wp.clone()};
 let wm=registry_witness_messages(&at,&ikv,&rv,expected,&xm,&wrong).unwrap();
 let ww=assemble_registry_witness(&at,&ikv,&rv,expected,&xm,&wrong,std::array::from_fn(|i|k[i].sign(&wm[i]).to_bytes())).unwrap();
 let hh=hash(&ww);let ss=root.sign(&witnessed_attempt_signing_message(expected,&xah,&pin,xbind,hh).unwrap()).to_bytes();
 assert!(reconcile_archived_endorsement(&gd,&rp,&ep,&xp,&at,&ikv,&rv,expected,&xm,&wrong,&ww,hh,&advanced_raw,&e,ss).is_err());
 }
 let out=reconcile_archived_endorsement(&gd,&rp,&ep,&xp,&at,&ikv,&rv,expected,&xm,&wp,&w,wh,&advanced_raw,&e,sig).unwrap();
 assert_eq!(out.observation.disposition,EndorsementDisposition::Retained);
 xah=out.attempt;xeh=out.observation.candidate;prev=wh;
 }
 let xp3=RegistryWitnessPin{binding:xbind,attempt:xah.clone(),endorsement:xeh.clone(),epoch:3,predecessor:prev};
 let mm=registry_witness_messages(&at,&ikv,&rv,expected,&xm,&xp3).unwrap();
 let xx=assemble_registry_witness(&at,&ikv,&rv,expected,&xm,&xp3,std::array::from_fn(|i|k[i].sign(&mm[i]).to_bytes())).unwrap();let xh=hash(&xx);
 assert!(!inspect_archived_attempts(&gd,&rp,&ep,&xp,&at,&ikv,&rv,expected,&xm,&xp3,&xx,xh).unwrap());
 let full=std::fs::read(&xp).unwrap();assert_eq!(full.len(),2*ARCHIVED_ATTEMPT_WIDTH);
 let mut corrupted=full.clone();corrupted[WITNESSED_ATTEMPT_WIDTH+192]^=1;std::fs::write(&xp,&corrupted).unwrap();
 assert!(inspect_archived_attempts(&gd,&rp,&ep,&xp,&at,&ikv,&rv,expected,&xm,&xp3,&xx,xh).is_err());
 std::fs::write(&xp,&full[..full.len()-1]).unwrap();assert!(inspect_archived_attempts(&gd,&rp,&ep,&xp,&at,&ikv,&rv,expected,&xm,&xp3,&xx,xh).is_err());
 let swapped=[&full[ARCHIVED_ATTEMPT_WIDTH..],&full[..ARCHIVED_ATTEMPT_WIDTH]].concat();std::fs::write(&xp,swapped).unwrap();
 assert!(inspect_archived_attempts(&gd,&rp,&ep,&xp,&at,&ikv,&rv,expected,&xm,&xp3,&xx,xh).is_err());
 std::fs::write(&xp,&full).unwrap();assert!(!inspect_archived_attempts(&gd,&rp,&ep,&xp,&at,&ikv,&rv,expected,&xm,&xp3,&xx,xh).unwrap());

 // Exhaust every incomplete byte length against a pre-retained exact pair.
 let en=make(xeh.epoch+1,xeh.tip,&advanced_raw);let mut rn=advanced_raw.clone();rn.extend(&en);
 let pn=AttemptPin{prior:xeh.clone(),candidate:EndorsementHead{epoch:xeh.epoch+1,tip:hash(&en)},record:hash(&rn)};
 let sn=root.sign(&witnessed_attempt_signing_message(expected,&xah,&pn,xbind,xh).unwrap()).to_bytes();
 let mut pair=witnessed_attempt_body(expected,&xah,&pn,xbind,xh).unwrap();pair.extend(sn);pair.extend(&xx);let ph=hash(&pair);
 let check=||inspect_archived_interruption(&gd,&rp,&ep,&xp,&at,&ikv,&rv,expected,&xm,&xp3,&xx,xh,&advanced_raw,&en,sn,ph).unwrap();
 // Check boundary lengths via full authenticated read-only inspection.
 let mut captured_receipts=Vec::new();let mut raw_examples=Vec::new();
 for n in 0..=704{
 let mut data=full.clone();data.extend(&pair[..n]);std::fs::write(&xp,&data).unwrap();
 let out=check();assert_eq!(out.candidate_bytes,n);
 assert_eq!(out.disposition,if n==0{ArchiveInterruption::Absent}else if n<320{ArchiveInterruption::PartialAuthorization}else if n<704{ArchiveInterruption::PartialWitness}else{ArchiveInterruption::ConsumedPending});
 assert_eq!(std::fs::read(&xp).unwrap(),data);

 let (receipt,raw)=observe_signed_interruption(&gd,&rp,&ep,&xp,&at,&ikv,&rv,expected,&xm,&xp3,&xx,xh,&advanced_raw,&en,sn,ph,|m|observer.sign(m).to_bytes()).unwrap();
 assert_eq!(receipt.report.observed_digest,hash(&data));assert_eq!(receipt.report.candidate_bytes,n);assert_eq!(receipt.report.disposition,out.disposition);
 assert_eq!(raw.len(),INTERRUPTION_RECEIPT_WIDTH);let rh=hash(&raw);
 assert_eq!(verify_interruption_receipt(&at,expected,&receipt,&raw,rh).unwrap(),rh);
 if [0,160,320,704].contains(&n){captured_receipts.push(raw.clone());raw_examples.push((EvidenceKind::ArchivedAttempt,raw.clone(),data.clone()));}
 if n==320{
 let mut corrupt=raw.clone();corrupt[225]^=1;assert!(verify_interruption_receipt(&at,expected,&receipt,&corrupt,hash(&corrupt)).is_err());
 assert!(verify_interruption_receipt(&at,[0x42;32],&receipt,&raw,rh).is_err());
 assert!(assemble_interruption_receipt(&at,expected,&receipt,root.sign(&interruption_signing_message(expected,&receipt).unwrap()).to_bytes()).is_err());
 let mut altered=receipt;altered.report.observed_digest[0]^=1;assert!(verify_interruption_receipt(&at,expected,&altered,&raw,rh).is_err());
 }

 assert_eq!(std::fs::read(&xp).unwrap(),data);
 }

 let op=base.join("interruption-observations");create_once(&op,&[]).unwrap();
 let genesis=ObservationHead{count:0,tip:[0;32]};let mut oh=genesis.clone();
 for raw in &captured_receipts{
 let msg=observation_chain_signing_message(&at,expected,xbind,&oh,raw).unwrap();
 let sig=observer.sign(&msg).to_bytes();
 let old=oh.clone();oh=retain_observation_receipt(&op,&at,expected,xbind,&oh,raw,sig).unwrap();
 assert_eq!(oh.count,old.count+1);
 assert!(retain_observation_receipt(&op,&at,expected,xbind,&old,raw,sig).is_err());
 }
 assert_eq!(oh.count,4);
 let preserved=std::fs::read(&op).unwrap();assert_eq!(preserved.len(),4*OBSERVATION_CHAIN_WIDTH);
 assert_eq!(inspect_observation_chain(&op,&at,expected,xbind,&oh).unwrap(),oh);
 assert!(inspect_observation_chain(&op,&at,expected,[0x44;32],&oh).is_err());
 assert!(inspect_observation_chain(&op,&at,expected,xbind,&genesis).is_err());
 let mut corrupt=preserved.clone();corrupt[80+225]^=1;std::fs::write(&op,&corrupt).unwrap();assert!(inspect_observation_chain(&op,&at,expected,xbind,&oh).is_err());
 std::fs::write(&op,&preserved[..preserved.len()-1]).unwrap();assert!(inspect_observation_chain(&op,&at,expected,xbind,&oh).is_err());
 std::fs::write(&op,&preserved[..3*OBSERVATION_CHAIN_WIDTH]).unwrap();assert!(inspect_observation_chain(&op,&at,expected,xbind,&oh).is_err());
 let swapped=[&preserved[OBSERVATION_CHAIN_WIDTH..2*OBSERVATION_CHAIN_WIDTH],&preserved[..OBSERVATION_CHAIN_WIDTH],&preserved[2*OBSERVATION_CHAIN_WIDTH..]].concat();std::fs::write(&op,swapped).unwrap();assert!(inspect_observation_chain(&op,&at,expected,xbind,&oh).is_err());
 std::fs::write(&op,&preserved).unwrap();
 assert_eq!(inspect_observation_chain(&op,&at,expected,xbind,&oh).unwrap(),oh);
 // Re-observation may be retained only with a fresh chained authorization.
 let raw=&captured_receipts[0];let msg=observation_chain_signing_message(&at,expected,xbind,&oh,raw).unwrap();
 assert!(retain_observation_receipt(&op,&at,expected,xbind,&oh,raw,root.sign(&msg).to_bytes()).is_err());
 let next=retain_observation_receipt(&op,&at,expected,xbind,&oh,raw,observer.sign(&msg).to_bytes()).unwrap();
 assert_eq!(next.count,5);assert!(std::fs::read(&op).unwrap().starts_with(&preserved));
 assert_eq!(inspect_observation_chain(&op,&at,expected,xbind,&next).unwrap(),next);

 std::fs::write(&xp,&full).unwrap();
 let fp=ObservationFinality{binding:xbind,registry_witness:xh,observation:next.clone(),epoch:1,predecessor:[0;32]};
 let fm=observation_finality_messages(&at,expected,&fp).unwrap();
 let fsig=std::array::from_fn(|i|k[i].sign(&fm[i]).to_bytes());
 let fr=assemble_observation_finality(&at,expected,&fp,fsig).unwrap();let fh=hash(&fr);
 assert_eq!(fr.len(),OBSERVATION_FINALITY_WIDTH);
 assert!(!inspect_finalized_observations(&gd,&rp,&ep,&xp,&op,&at,&ikv,&rv,expected,&xm,&xp3,&xx,&fp,&fr,fh).unwrap());
 let mut duplicate=fsig;duplicate[1]=fsig[0];assert!(assemble_observation_finality(&at,expected,&fp,duplicate).is_err());
 let complete_ob=std::fs::read(&op).unwrap();
 // A separately re-signed divergent local history.
 std::fs::write(&op,[]).unwrap();let mut alt=genesis.clone();
 for raw in captured_receipts.iter().rev(){
 let msg=observation_chain_signing_message(&at,expected,xbind,&alt,raw).unwrap();
 alt=retain_observation_receipt(&op,&at,expected,xbind,&alt,raw,observer.sign(&msg).to_bytes()).unwrap();
 }
 let raw=&captured_receipts[0];let msg=observation_chain_signing_message(&at,expected,xbind,&alt,raw).unwrap();
 alt=retain_observation_receipt(&op,&at,expected,xbind,&alt,raw,observer.sign(&msg).to_bytes()).unwrap();
 assert_eq!(alt.count,next.count);assert_ne!(alt.tip,next.tip);
 assert!(inspect_finalized_observations(&gd,&rp,&ep,&xp,&op,&at,&ikv,&rv,expected,&xm,&xp3,&xx,&fp,&fr,fh).is_err());
 let ap=ObservationFinality{observation:alt,..fp.clone()};let am=observation_finality_messages(&at,expected,&ap).unwrap();
 let ar=assemble_observation_finality(&at,expected,&ap,std::array::from_fn(|i|k[i].sign(&am[i]).to_bytes())).unwrap();
 assert!(inspect_finalized_observations(&gd,&rp,&ep,&xp,&op,&at,&ikv,&rv,expected,&xm,&xp3,&xx,&ap,&ar,fh).is_err());
 // Negative control: replacing the trusted finality digest as well accepts the altered history.
 assert!(!inspect_finalized_observations(&gd,&rp,&ep,&xp,&op,&at,&ikv,&rv,expected,&xm,&xp3,&xx,&ap,&ar,hash(&ar)).unwrap());
 std::fs::write(&op,&complete_ob).unwrap();
 assert!(!inspect_finalized_observations(&gd,&rp,&ep,&xp,&op,&at,&ikv,&rv,expected,&xm,&xp3,&xx,&fp,&fr,fh).unwrap());

 let flp=base.join("finality-succession");create_once(&flp,&[]).unwrap();
 let mut first=fr.clone();first.extend(&xx);let fg=hash(&first);
 let zero=FinalityHead{count:0,tip:[0;32]};
 let retain=|head:&FinalityHead,frame:&[u8],g:Hash|retain_finality_successor(&gd,&rp,&ep,&xp,&op,&flp,&at,&ikv,&rv,expected,&xm,xbind,g,head,frame);
 let inspect=|head:&FinalityHead,g:Hash|inspect_finality_succession(&gd,&rp,&ep,&xp,&op,&flp,&at,&ikv,&rv,expected,&xm,xbind,g,head);
 assert!(retain(&zero,&first,[0x22;32]).is_err());
 let one=retain(&zero,&first,fg).unwrap();assert_eq!(one.count,1);assert_eq!(inspect(&one,fg).unwrap(),one);
 assert!(retain(&zero,&first,fg).is_err());assert!(retain(&one,&first,fg).is_err());
 let msg=observation_chain_signing_message(&at,expected,xbind,&next,&captured_receipts[1]).unwrap();
 let advanced=retain_observation_receipt(&op,&at,expected,xbind,&next,&captured_receipts[1],observer.sign(&msg).to_bytes()).unwrap();
 let second_pin=ObservationFinality{observation:advanced,epoch:2,predecessor:one.tip,..fp.clone()};
 let m=observation_finality_messages(&at,expected,&second_pin).unwrap();
 let mut second=assemble_observation_finality(&at,expected,&second_pin,std::array::from_fn(|i|k[i].sign(&m[i]).to_bytes())).unwrap();second.extend(&xx);
 let two=retain(&one,&second,fg).unwrap();assert_eq!(two.count,2);assert_eq!(inspect(&two,fg).unwrap(),two);
 let original=std::fs::read(&flp).unwrap();assert_eq!(original.len(),2*FINALITY_SUCCESSION_WIDTH);
 std::fs::write(&flp,&original[..original.len()-1]).unwrap();assert!(inspect(&two,fg).is_err());
 std::fs::write(&flp,&first).unwrap();assert!(inspect(&two,fg).is_err());
 let reversed=[second.as_slice(),first.as_slice()].concat();std::fs::write(&flp,reversed).unwrap();assert!(inspect(&two,fg).is_err());
 std::fs::write(&flp,&original).unwrap();
 let original_obs=std::fs::read(&op).unwrap();
 std::fs::write(&op,&complete_ob).unwrap();assert!(inspect(&two,fg).is_err());
 std::fs::write(&op,&original_obs).unwrap();
 assert_eq!(inspect(&two,fg).unwrap(),two);

 let check_finality=||inspect_finality_interruption(&gd,&rp,&ep,&xp,&op,&flp,&at,&ikv,&rv,expected,&xm,xbind,fg,&one,&second,hash(&second)).unwrap();
 for n in 0..=760{
 let mut bytes=first.clone();bytes.extend(&second[..n]);std::fs::write(&flp,&bytes).unwrap();
 let out=check_finality();assert_eq!(out.candidate_bytes,n);assert_eq!(out.observed_digest,hash(&bytes));
 assert_eq!(out.disposition,if n==0{FinalityInterruption::Absent}else if n<376{FinalityInterruption::PartialFinality}else if n<760{FinalityInterruption::PartialRegistryWitness}else{FinalityInterruption::CompleteObserved});
 assert_eq!(std::fs::read(&flp).unwrap(),bytes);

 let (r,raw)=observe_signed_finality_interruption(&gd,&rp,&ep,&xp,&op,&flp,&at,&ikv,&rv,expected,&xm,xbind,fg,&one,&second,hash(&second),|m|observer.sign(m).to_bytes()).unwrap();
 assert_eq!(r.report.disposition,out.disposition);assert_eq!(r.report.candidate_bytes,n);assert_eq!(r.report.observed_digest,hash(&bytes));
 let rh=hash(&raw);assert_eq!(raw.len(),FINALITY_INTERRUPTION_RECEIPT_WIDTH);assert_eq!(verify_finality_interruption_receipt(&at,expected,&r,&raw,rh).unwrap(),rh);
 if [0,188,376,760].contains(&n){raw_examples.push((EvidenceKind::Finality,raw.clone(),bytes.clone()));}
 if n==376{
 let mut corrupt=raw.clone();corrupt[225]^=1;assert!(verify_finality_interruption_receipt(&at,expected,&r,&corrupt,hash(&corrupt)).is_err());
 assert!(verify_finality_interruption_receipt(&at,expected,&r,&raw,[0;32]).is_err());
 assert!(verify_finality_interruption_receipt(&at,[0x42;32],&r,&raw,rh).is_err());
 assert!(assemble_finality_interruption_receipt(&at,expected,&r,root.sign(&finality_interruption_signing_message(expected,&r).unwrap()).to_bytes()).is_err());
 let mut altered=r;altered.candidate[0]^=1;assert!(verify_finality_interruption_receipt(&at,expected,&altered,&raw,rh).is_err());
 }
 assert_eq!(std::fs::read(&flp).unwrap(),bytes);

 }

 let rawp=base.join("raw-interruption-evidence");create_once(&rawp,&[]).unwrap();
 let ez=EvidenceHead{count:0,tip:[0;32]};let mut ev=ez.clone();
 for (kind,receipt,evidence) in &raw_examples{
 let msg=raw_evidence_signing_message(&at,expected,xbind,fg,&ev,*kind,receipt,evidence).unwrap();let sig=observer.sign(&msg).to_bytes();
 let old=ev.clone();ev=retain_raw_evidence(&rawp,&at,expected,xbind,fg,&ev,*kind,receipt,evidence,sig).unwrap();
 assert!(retain_raw_evidence(&rawp,&at,expected,xbind,fg,&old,*kind,receipt,evidence,sig).is_err());
 }
 assert_eq!(ev.count,8);assert_eq!(inspect_raw_evidence(&rawp,&at,expected,xbind,fg,&ev).unwrap(),ev);
 let frozen=std::fs::read(&rawp).unwrap();assert_eq!(frozen.len(),raw_examples.iter().map(|(_,_,e)|e.len()+RAW_EVIDENCE_OVERHEAD).sum::<usize>());
 let (kind,receipt,evidence)=&raw_examples[0];let mut corrupt=evidence.clone();corrupt[0]^=1;
 assert!(raw_evidence_signing_message(&at,expected,xbind,fg,&ev,*kind,receipt,&corrupt).is_err());
 assert!(raw_evidence_signing_message(&at,expected,xbind,fg,&ev,EvidenceKind::Finality,receipt,evidence).is_err());
 assert!(inspect_raw_evidence(&rawp,&at,expected,xbind,[0x77;32],&ev).is_err());
 let mut changed=frozen.clone();changed[378]^=1;std::fs::write(&rawp,&changed).unwrap();assert!(inspect_raw_evidence(&rawp,&at,expected,xbind,fg,&ev).is_err());
 std::fs::write(&rawp,&frozen[..frozen.len()-1]).unwrap();assert!(inspect_raw_evidence(&rawp,&at,expected,xbind,fg,&ev).is_err());
 let mut changed=frozen.clone();changed[81..89].copy_from_slice(&u64::MAX.to_be_bytes());std::fs::write(&rawp,&changed).unwrap();assert!(inspect_raw_evidence(&rawp,&at,expected,xbind,fg,&ev).is_err());
 std::fs::write(&rawp,&frozen).unwrap();assert_eq!(inspect_raw_evidence(&rawp,&at,expected,xbind,fg,&ev).unwrap(),ev);

 let streamed=inspect_raw_evidence_stream(&rawp,&at,expected,xbind,fg,&ev).unwrap();
 assert_eq!(streamed.head,replay_raw_evidence(&at,expected,xbind,fg,&frozen).unwrap());
 assert_eq!(streamed.bytes,frozen.len());assert_eq!(streamed.digest,hash(&frozen));
 assert_eq!(streamed.largest_frame,raw_examples.iter().map(|(_,_,e)|e.len()+RAW_EVIDENCE_OVERHEAD).max().unwrap());
 assert!(evidence_budget(RAW_EVIDENCE_LIMIT-442,8191,442).is_ok());
 assert!(evidence_budget(RAW_EVIDENCE_LIMIT-441,8191,442).is_err());
 assert!(evidence_budget(0,8192,442).is_err());
 assert!(evidence_budget(1,0,usize::MAX).is_err());
 // Generate an actual full-count ledger in a single sequential fixture write.
 let cp=base.join("raw-capacity");create_once(&cp,&[]).unwrap();let mut cf=open_evidence(&cp,true).unwrap();
 let mut ch=ez.clone();let (kind,receipt,evidence)=&raw_examples[0];
 for _ in 0..RAW_EVIDENCE_COUNT_LIMIT{
 let mut frame=raw_evidence_body(&at,expected,xbind,fg,&ch,*kind,receipt,evidence).unwrap();
 let sig=observer.sign(&raw_evidence_message(xbind,fg,&frame)).to_bytes();frame.extend(sig);cf.write_all(&frame).unwrap();
 ch=EvidenceHead{count:ch.count+1,tip:hash(&frame)};
 }
 cf.sync_all().unwrap();drop(cf);
 let cap=inspect_raw_evidence_stream(&cp,&at,expected,xbind,fg,&ch).unwrap();assert_eq!(cap.head.count,8192);
 assert!(retain_raw_evidence(&cp,&at,expected,xbind,fg,&ch,*kind,receipt,evidence,[0;64]).is_err());
 assert_eq!(inspect_raw_evidence_stream(&cp,&at,expected,xbind,fg,&ch).unwrap(),cap);
 // Actual over-byte-limit file rejected before any frame allocation.
 let bp=base.join("raw-byte-overflow");create_once(&bp,&[]).unwrap();
 let bf=open_evidence(&bp,true).unwrap();bf.set_len((RAW_EVIDENCE_LIMIT+1)as u64).unwrap();drop(bf);
 assert!(inspect_raw_evidence_stream(&bp,&at,expected,xbind,fg,&ez).is_err());

 // Exact byte ceiling with synthetic signed observation inventories.
 // These qualify archival byte budgets, not the underlying histories.
 let bytep=base.join("raw-exact-byte-capacity");create_once(&bytep,&[]).unwrap();
 let mut bf=open_evidence(&bytep,true).unwrap();let mut bh=ez.clone();let mut remaining=RAW_EVIDENCE_LIMIT;
 while remaining>0{
 let size=remaining.min(RAW_EVIDENCE_MAX_FRAME);
 assert!(size>=RAW_EVIDENCE_OVERHEAD);
 let n=size-RAW_EVIDENCE_OVERHEAD;let evidence=vec![0x5a;n];
 let prior_count=(n/ARCHIVED_ATTEMPT_WIDTH).min(ATTEMPT_LIMIT-1);
 let rr=InterruptionReceipt{binding:xbind,witness:xh,candidate:ph,prior:AttemptHead{count:prior_count as u64,tip:if prior_count==0{[0;32]}else{[0x44;32]}},report:ArchiveInterruptionReport{disposition:ArchiveInterruption::Conflicting,observed_bytes:n,observed_digest:hash(&evidence),candidate_bytes:n-prior_count*ARCHIVED_ATTEMPT_WIDTH}};
 let receipt=assemble_interruption_receipt(&at,expected,&rr,observer.sign(&interruption_signing_message(expected,&rr).unwrap()).to_bytes()).unwrap();
 let mut frame=raw_evidence_body(&at,expected,xbind,fg,&bh,EvidenceKind::ArchivedAttempt,&receipt,&evidence).unwrap();
 let sig=observer.sign(&raw_evidence_message(xbind,fg,&frame)).to_bytes();frame.extend(sig);assert_eq!(frame.len(),size);bf.write_all(&frame).unwrap();
 bh=EvidenceHead{count:bh.count+1,tip:hash(&frame)};remaining-=size;
 }
 bf.sync_all().unwrap();drop(bf);
 assert_eq!(std::fs::metadata(&bytep).unwrap().len(),RAW_EVIDENCE_LIMIT as u64);
 let exact=inspect_raw_evidence_stream(&bytep,&at,expected,xbind,fg,&bh).unwrap();assert_eq!(exact.bytes,RAW_EVIDENCE_LIMIT);assert_eq!(exact.head.count,6);
 assert!(retain_raw_evidence(&bytep,&at,expected,xbind,fg,&bh,*kind,receipt,evidence,[0;64]).is_err());
 assert_eq!(inspect_raw_evidence_stream(&bytep,&at,expected,xbind,fg,&bh).unwrap(),exact);
 // Isolated processes: same file and fixed head, respective production verification policies.
 let bench=base.join("raw-bench");std::fs::create_dir(&bench).unwrap();
 for (name,data) in [("constitution",expected.as_slice()),("binding",xbind.as_slice()),("genesis",fg.as_slice()),("tip",bh.tip.as_slice())]{create_once(&bench.join(name),data).unwrap();}
 for mode in ["legacy","stream"]{
 let status=std::process::Command::new(std::env::current_exe().unwrap()).args(["--exact","internal::tests::raw_benchmark_child","--nocapture"]).env("QUARTZ_G254_BASE",&base).env("QUARTZ_G254_CASE",&bench).env("QUARTZ_G254_MODE",mode).status().unwrap();assert!(status.success());
 }
 // Actual writer interruption; compare exact retained prefix without repair.
 let kp=base.join("raw-kill");create_once(&kp,&[]).unwrap();
 let (kk,kr,ke)=&raw_examples[0];
 let ks=observer.sign(&raw_evidence_signing_message(&at,expected,xbind,fg,&ez,*kk,kr,ke).unwrap()).to_bytes();
 let mut kframe=raw_evidence_body(&at,expected,xbind,fg,&ez,*kk,kr,ke).unwrap();kframe.extend(ks);
 let kh=EvidenceHead{count:1,tip:hash(&kframe)};
 for mode in 0..6{
 let cb=base.join(format!("raw-kill-{mode}"));std::fs::create_dir(&cb).unwrap();
 for (name,data) in [("constitution",expected.as_slice()),("binding",xbind.as_slice()),("genesis",fg.as_slice()),("receipt",kr.as_slice()),("evidence",ke.as_slice()),("signature",ks.as_slice())]{create_once(&cb.join(name),data).unwrap();}
 let mut child=std::process::Command::new(std::env::current_exe().unwrap()).args(["--exact","internal::tests::raw_termination_child","--nocapture"]).env("QUARTZ_G254_BASE",&base).env("QUARTZ_G254_CASE",&cb).env("QUARTZ_G254_MODE",mode.to_string()).spawn().unwrap();
 let deadline=std::time::Instant::now()+std::time::Duration::from_secs(30);
 loop{if cb.join("ready").exists(){break}if let Some(st)=child.try_wait().unwrap(){panic!("raw child exited {st}")}if std::time::Instant::now()>=deadline{let _=child.kill();let _=child.wait();panic!("raw child timeout")}std::thread::sleep(std::time::Duration::from_millis(10));}
 child.kill().unwrap();assert_eq!(child.wait().unwrap().signal(),Some(9));
 let got=std::fs::read(&kp).unwrap();let n=match mode{0=>0,1=>44,2=>200,3=>378+ke.len()/2,_=>kframe.len()};
 assert_eq!(got,&kframe[..n]);
 if n==0{assert_eq!(inspect_raw_evidence(&kp,&at,expected,xbind,fg,&ez).unwrap(),ez);}
 else if n==kframe.len(){assert_eq!(inspect_raw_evidence(&kp,&at,expected,xbind,fg,&kh).unwrap(),kh);}
 else{assert!(inspect_raw_evidence(&kp,&at,expected,xbind,fg,&ez).is_err());}
 assert_eq!(std::fs::read(&kp).unwrap(),got);
 println!("G254 RAW SIGKILL mode={mode} bytes={n} exact_prefix=true");
 std::fs::write(&kp,[]).unwrap();
 }

 let rp_final=RawEvidenceFinality{binding:xbind,genesis:fg,head:bh.clone(),bytes:exact.bytes as u64,digest:exact.digest};
 let rm=raw_finality_messages(&at,expected,&rp_final).unwrap();let rs=std::array::from_fn(|i|k[i].sign(&rm[i]).to_bytes());
 let rf=assemble_raw_finality(&at,expected,&rp_final,rs).unwrap();let rh=hash(&rf);
 assert_eq!(rf.len(),RAW_FINALITY_WIDTH);assert_eq!(inspect_raw_finality(&bytep,&at,expected,&rp_final,&rf,rh).unwrap(),exact);
 let mut dup=rs;dup[1]=rs[0];assert!(assemble_raw_finality(&at,expected,&rp_final,dup).is_err());
 let wrong=RawEvidenceFinality{bytes:rp_final.bytes-1,..rp_final.clone()};let wm=raw_finality_messages(&at,expected,&wrong).unwrap();let wr=assemble_raw_finality(&at,expected,&wrong,std::array::from_fn(|i|k[i].sign(&wm[i]).to_bytes())).unwrap();
 assert!(inspect_raw_finality(&bytep,&at,expected,&wrong,&wr,hash(&wr)).is_err());
 let old=RawEvidenceFinality{binding:xbind,genesis:fg,head:ev.clone(),bytes:streamed.bytes as u64,digest:streamed.digest};
 let om=raw_finality_messages(&at,expected,&old).unwrap();let oraw=assemble_raw_finality(&at,expected,&old,std::array::from_fn(|i|k[i].sign(&om[i]).to_bytes())).unwrap();
 assert!(inspect_raw_finality(&rawp,&at,expected,&old,&oraw,rh).is_err());
 assert_eq!(inspect_raw_finality(&rawp,&at,expected,&old,&oraw,hash(&oraw)).unwrap(),streamed);
 assert!(inspect_raw_finality(&rawp,&at,expected,&rp_final,&rf,rh).is_err());

 {
 let sl=base.join("raw-finality-succession");create_once(&sl,&[]).unwrap();
 let zero=RawSuccessionHead{count:0,tip:[0;32]};
 let m=raw_succession_messages(&at,expected,&zero,&oraw).unwrap();
 let first=assemble_raw_successor(&at,expected,&zero,&oraw,std::array::from_fn(|i|k[i].sign(&m[i]).to_bytes())).unwrap();let pin=hash(&first);
 assert!(retain_raw_successor(&rawp,&sl,&at,expected,xbind,fg,[0x22;32],&zero,&first).is_err());
 let one=retain_raw_successor(&rawp,&sl,&at,expected,xbind,fg,pin,&zero,&first).unwrap();
 assert!(retain_raw_successor(&rawp,&sl,&at,expected,xbind,fg,pin,&zero,&first).is_err());
 let m=raw_succession_messages(&at,expected,&one,&oraw).unwrap();
 let unchanged=assemble_raw_successor(&at,expected,&one,&oraw,std::array::from_fn(|i|k[i].sign(&m[i]).to_bytes())).unwrap();
 assert!(retain_raw_successor(&rawp,&sl,&at,expected,xbind,fg,pin,&one,&unchanged).is_err());
 let (kind,receipt,evidence)=&raw_examples[0];
 let m=raw_evidence_signing_message(&at,expected,xbind,fg,&ev,*kind,receipt,evidence).unwrap();
 let nh=retain_raw_evidence(&rawp,&at,expected,xbind,fg,&ev,*kind,receipt,evidence,observer.sign(&m).to_bytes()).unwrap();
 let nr=inspect_raw_evidence_stream(&rawp,&at,expected,xbind,fg,&nh).unwrap();
 let np=RawEvidenceFinality{head:nh,bytes:nr.bytes as u64,digest:nr.digest,..old.clone()};
 let m=raw_finality_messages(&at,expected,&np).unwrap();let envelope=assemble_raw_finality(&at,expected,&np,std::array::from_fn(|i|k[i].sign(&m[i]).to_bytes())).unwrap();
 let m=raw_succession_messages(&at,expected,&one,&envelope).unwrap();
 let second=assemble_raw_successor(&at,expected,&one,&envelope,std::array::from_fn(|i|k[i].sign(&m[i]).to_bytes())).unwrap();
 let two=retain_raw_successor(&rawp,&sl,&at,expected,xbind,fg,pin,&one,&second).unwrap();
 assert_eq!(inspect_raw_succession(&rawp,&sl,&at,expected,xbind,fg,pin,&two).unwrap(),two);
 let preserved=std::fs::read(&sl).unwrap();let epreserve=std::fs::read(&rawp).unwrap();
 std::fs::write(&sl,&preserved[..preserved.len()-1]).unwrap();assert!(inspect_raw_succession(&rawp,&sl,&at,expected,xbind,fg,pin,&two).is_err());
 std::fs::write(&sl,&first).unwrap();assert!(inspect_raw_succession(&rawp,&sl,&at,expected,xbind,fg,pin,&two).is_err());
 std::fs::write(&sl,[second.as_slice(),first.as_slice()].concat()).unwrap();assert!(inspect_raw_succession(&rawp,&sl,&at,expected,xbind,fg,pin,&two).is_err());
 std::fs::write(&sl,&preserved).unwrap();std::fs::write(&rawp,&frozen).unwrap();assert!(inspect_raw_succession(&rawp,&sl,&at,expected,xbind,fg,pin,&two).is_err());
 std::fs::write(&rawp,&epreserve).unwrap();assert_eq!(inspect_raw_succession(&rawp,&sl,&at,expected,xbind,fg,pin,&two).unwrap(),two);

 let mut succession_examples=Vec::new();
 let check=||inspect_raw_succession_interruption(&rawp,&sl,&at,expected,xbind,fg,pin,&one,&second,hash(&second)).unwrap();
 for n in 0..=624{
 let mut bytes=first.clone();bytes.extend(&second[..n]);std::fs::write(&sl,&bytes).unwrap();
 let r=check();assert_eq!(r.candidate_bytes,n);assert_eq!(r.observed_bytes,bytes.len());assert_eq!(r.observed_digest,hash(&bytes));
 assert_eq!(r.disposition,if n==0{RawSuccessionInterruption::Absent}else if n<48{RawSuccessionInterruption::PartialHeader}else if n<432{RawSuccessionInterruption::PartialFinality}else if n<624{RawSuccessionInterruption::PartialSignatures}else{RawSuccessionInterruption::CompleteObserved});
 assert_eq!(std::fs::read(&sl).unwrap(),bytes);
 let (signed,raw)=observe_signed_succession_interruption(&rawp,&sl,&at,expected,xbind,fg,pin,&one,&second,hash(&second),|m|observer.sign(m).to_bytes()).unwrap();
 assert_eq!(signed.report.disposition,r.disposition);assert_eq!(signed.report.observed_digest,hash(&bytes));assert_eq!(signed.report.candidate_bytes,n);
 if [0,24,240,528,624].contains(&n){succession_examples.push((raw.clone(),bytes.clone()));}
 let fixed=hash(&raw);assert_eq!(raw.len(),RAW_SUCCESSION_RECEIPT_WIDTH);assert_eq!(verify_succession_receipt(&at,expected,&signed,&raw,fixed).unwrap(),fixed);
 if n==432{
 let mut corrupt=raw.clone();corrupt[257]^=1;assert!(verify_succession_receipt(&at,expected,&signed,&corrupt,hash(&corrupt)).is_err());
 assert!(verify_succession_receipt(&at,expected,&signed,&raw,[0;32]).is_err());
 assert!(verify_succession_receipt(&at,[0x42;32],&signed,&raw,fixed).is_err());
 assert!(assemble_succession_receipt(&at,expected,&signed,root.sign(&succession_receipt_signing_message(expected,&signed).unwrap()).to_bytes()).is_err());
 let mut altered=signed;altered.succession_genesis[0]^=1;assert!(verify_succession_receipt(&at,expected,&altered,&raw,fixed).is_err());
 }
 assert_eq!(std::fs::read(&sl).unwrap(),bytes);
 }
 println!("G260 succession receipt: 625 signed observations, 623 incomplete lengths and five adversarial receipt checks");
 let mut conflict=preserved.clone();conflict[624]^=1;std::fs::write(&sl,&conflict).unwrap();assert_eq!(check().disposition,RawSuccessionInterruption::Conflicting);
 assert!(inspect_raw_succession_interruption(&rawp,&sl,&at,expected,xbind,fg,pin,&one,&second,[0x99;32]).is_err());
 std::fs::write(&sl,&preserved).unwrap();

 // Actual successor writer interruptions; all pins originate in the parent fixture.
 for mode in 0..6{
 std::fs::write(&sl,&first).unwrap();
 let cb=base.join(format!("raw-succession-kill-{mode}"));std::fs::create_dir(&cb).unwrap();
 for (name,data) in [("constitution",expected.as_slice()),("binding",xbind.as_slice()),("genesis",fg.as_slice()),("pin",pin.as_slice()),("prior",one.tip.as_slice()),("candidate",second.as_slice())]{create_once(&cb.join(name),data).unwrap();}
 let mut child=std::process::Command::new(std::env::current_exe().unwrap()).args(["--exact","internal::tests::raw_succession_termination_child","--nocapture"]).env("QUARTZ_G259_BASE",&base).env("QUARTZ_G259_CASE",&cb).env("QUARTZ_G259_MODE",mode.to_string()).spawn().unwrap();
 let deadline=std::time::Instant::now()+std::time::Duration::from_secs(30);
 loop{if cb.join("ready").exists(){break}if let Some(st)=child.try_wait().unwrap(){panic!("succession child exited {st}")}if std::time::Instant::now()>=deadline{let _=child.kill();let _=child.wait();panic!("succession child timeout")}std::thread::sleep(std::time::Duration::from_millis(10));}
 child.kill().unwrap();assert_eq!(child.wait().unwrap().signal(),Some(9));
 let n=match mode{0=>0,1=>24,2=>240,3=>528,_=>624};let r=check();
 assert_eq!(r.candidate_bytes,n);assert_eq!(r.disposition,match mode{0=>RawSuccessionInterruption::Absent,1=>RawSuccessionInterruption::PartialHeader,2=>RawSuccessionInterruption::PartialFinality,3=>RawSuccessionInterruption::PartialSignatures,_=>RawSuccessionInterruption::CompleteObserved});
 let mut bytes=first.clone();bytes.extend(&second[..n]);assert_eq!(std::fs::read(&sl).unwrap(),bytes);assert_eq!(r.observed_digest,hash(&bytes));
 assert_eq!(std::fs::read(&rawp).unwrap(),epreserve);
 println!("G259 SUCCESSION SIGKILL mode={mode} bytes={n} disposition={:?}",r.disposition);
 }
 std::fs::write(&sl,&preserved).unwrap();

 // Append third-family receipts to an isolated copy of a qualified legacy ledger.
 // Avoid changing the live raw evidence fixture used by the successor under test.
 let mix=base.join("three-family-evidence");create_once(&mix,&epreserve).unwrap();
 let initial=inspect_raw_evidence_stream(&mix,&at,expected,xbind,fg,&np.head).unwrap();
 let mut mh=initial.head.clone();let policy=MixedEvidencePolicy{succession_genesis:pin,archive_pin:None};
 for (receipt,evidence) in &succession_examples{
 let m=raw_evidence_signing_message(&at,expected,xbind,fg,&mh,EvidenceKind::Succession,receipt,evidence).unwrap();
 let sig=observer.sign(&m).to_bytes();
 assert!(retain_raw_evidence(&mix,&at,expected,xbind,fg,&mh,EvidenceKind::Succession,receipt,evidence,sig).is_err());
 mh=retain_mixed_evidence(&mix,&at,expected,xbind,fg,&mh,EvidenceKind::Succession,receipt,evidence,sig,policy).unwrap();
 }
 let mixed=std::fs::read(&mix).unwrap();assert!(mixed.starts_with(&epreserve));
 assert_eq!(mixed.len(),epreserve.len()+succession_examples.iter().map(|(_,e)|e.len()+474).sum::<usize>());
 let mr=inspect_mixed_evidence(&mix,&at,expected,xbind,fg,&mh,policy).unwrap();
 assert_eq!(mr.head.count,initial.head.count+5);assert_eq!(mr.digest,hash(&mixed));
 assert_eq!(replay_raw_evidence(&at,expected,xbind,fg,&mixed).unwrap(),mh);
 let (receipt,evidence)=&succession_examples[0];let mut corrupt=evidence.clone();corrupt[0]^=1;
 assert!(raw_evidence_signing_message(&at,expected,xbind,fg,&mh,EvidenceKind::Succession,receipt,&corrupt).is_err());
 assert!(raw_evidence_signing_message(&at,expected,xbind,fg,&mh,EvidenceKind::Finality,receipt,evidence).is_err());
 let mut corrupt=mixed.clone();corrupt[epreserve.len()+80]=1;std::fs::write(&mix,&corrupt).unwrap();
 assert!(inspect_mixed_evidence(&mix,&at,expected,xbind,fg,&mh,policy).is_err());
 std::fs::write(&mix,&mixed[..mixed.len()-1]).unwrap();assert!(inspect_mixed_evidence(&mix,&at,expected,xbind,fg,&mh,policy).is_err());
 std::fs::write(&mix,&mixed).unwrap();
 assert_eq!(inspect_mixed_evidence(&mix,&at,expected,xbind,fg,&mh,policy).unwrap(),mr);

 assert!(inspect_raw_evidence_stream(&mix,&at,expected,xbind,fg,&mh).is_err());
 assert!(inspect_mixed_evidence(&mix,&at,expected,xbind,fg,&mh,MixedEvidencePolicy{succession_genesis:[0x77;32],archive_pin:None}).is_err());
 assert!(inspect_raw_succession(&mix,&sl,&at,expected,xbind,fg,pin,&two).is_err());
 let (receipt,evidence)=&succession_examples[0];
 let mut foreign=decode_succession_receipt(&at,expected,receipt).unwrap();foreign.succession_genesis=[0x77;32];
 let rr=assemble_succession_receipt(&at,expected,&foreign,observer.sign(&succession_receipt_signing_message(expected,&foreign).unwrap()).to_bytes()).unwrap();
 let m=raw_evidence_signing_message(&at,expected,xbind,fg,&mh,EvidenceKind::Succession,&rr,evidence).unwrap();
 assert!(retain_mixed_evidence(&mix,&at,expected,xbind,fg,&mh,EvidenceKind::Succession,&rr,evidence,observer.sign(&m).to_bytes(),policy).is_err());
 assert_eq!(std::fs::read(&mix).unwrap(),mixed);

 // New identity-bound archive is a distinct ledger, not a rewrite of G261.
 let identity=MixedArchiveIdentity{archive:[0xa3;32],binding:xbind,genesis:fg,succession_genesis:pin};
 let iraw=assemble_mixed_identity(&at,expected,&identity,custodian.sign(&mixed_identity_message(expected,&identity).unwrap()).to_bytes()).unwrap();let ipin=hash(&iraw);
 assert_eq!(iraw.len(),MIXED_ARCHIVE_ID_WIDTH);
 let ip=base.join("identified-archive");create_once(&ip,&[]).unwrap();
 let mut ih=ez.clone();let mut examples=raw_examples.clone();for (r,e) in &succession_examples{examples.push((EvidenceKind::Succession,r.clone(),e.clone()));}
 for (kind,r,e) in &examples{
 let m=identified_archive_signing_message(&at,expected,&identity,&iraw,ipin,&ih,*kind,r,e).unwrap();
 ih=retain_identified_archive(&ip,&at,expected,&identity,&iraw,ipin,&ih,*kind,r,e,observer.sign(&m).to_bytes()).unwrap();
 }
 let ireport=inspect_identified_archive(&ip,&at,expected,&identity,&iraw,ipin,&ih).unwrap();assert_eq!(ireport.head.count,13);
 assert!(inspect_mixed_evidence(&ip,&at,expected,xbind,fg,&ih,policy).is_err());
 assert!(inspect_raw_evidence_stream(&ip,&at,expected,xbind,fg,&ih).is_err());
 assert!(inspect_identified_archive(&mix,&at,expected,&identity,&iraw,ipin,&mh).is_err());
 let other=MixedArchiveIdentity{archive:[0xa4;32],..identity.clone()};
 let otherraw=assemble_mixed_identity(&at,expected,&other,custodian.sign(&mixed_identity_message(expected,&other).unwrap()).to_bytes()).unwrap();
 assert!(inspect_identified_archive(&ip,&at,expected,&other,&otherraw,hash(&otherraw),&ih).is_err());
 assert!(assemble_mixed_identity(&at,expected,&identity,observer.sign(&mixed_identity_message(expected,&identity).unwrap()).to_bytes()).is_err());
 // Full count fixture with all three types; one sequential write, then replay.
 let fullp=base.join("identified-archive-count");create_once(&fullp,&[]).unwrap();let mut full=open_evidence(&fullp,true).unwrap();let mut hh=ez.clone();
 let apolicy=MixedEvidencePolicy{succession_genesis:pin,archive_pin:Some(ipin)};
 for i in 0..RAW_EVIDENCE_COUNT_LIMIT{
 let (kind,r,e)=&examples[i%examples.len()];
 let m=identified_archive_signing_message(&at,expected,&identity,&iraw,ipin,&hh,*kind,r,e).unwrap();
 let mut frame=raw_evidence_body(&at,expected,xbind,fg,&hh,*kind,r,e).unwrap();frame.extend(observer.sign(&m).to_bytes());full.write_all(&frame).unwrap();hh=EvidenceHead{count:hh.count+1,tip:hash(&frame)};
 }
 full.sync_all().unwrap();drop(full);
 let fullr=inspect_identified_archive(&fullp,&at,expected,&identity,&iraw,ipin,&hh).unwrap();assert_eq!(fullr.head.count,8192);
 let (kind,r,e)=&examples[0];assert!(retain_identified_archive(&fullp,&at,expected,&identity,&iraw,ipin,&hh,*kind,r,e,[0;64]).is_err());
 assert_eq!(inspect_identified_archive(&fullp,&at,expected,&identity,&iraw,ipin,&hh).unwrap(),fullr);
 assert!(evidence_budget(RAW_EVIDENCE_LIMIT-474,8191,474).is_ok());assert!(evidence_budget(RAW_EVIDENCE_LIMIT-473,8191,474).is_err());
 let over=base.join("identified-overflow");create_once(&over,&[]).unwrap();let of=open_evidence(&over,true).unwrap();of.set_len((RAW_EVIDENCE_LIMIT+1)as u64).unwrap();drop(of);
 assert!(inspect_identified_archive(&over,&at,expected,&identity,&iraw,ipin,&ez).is_err());

 // Logical empty-state authentication, separate from physical file identity.
 let empty=base.join("identified-empty");create_once(&empty,&[]).unwrap();
 let ec=assemble_empty_archive(&at,expected,ipin,custodian.sign(&empty_archive_message(expected,ipin).unwrap()).to_bytes()).unwrap();let ec_pin=hash(&ec);
 assert_eq!(ec.len(),EMPTY_ARCHIVE_CHECKPOINT_WIDTH);
 assert_eq!(inspect_empty_archive(&empty,&at,expected,&identity,&iraw,ipin,&ec,ec_pin).unwrap().bytes,0);
 assert!(inspect_empty_archive(&empty,&at,expected,&other,&otherraw,hash(&otherraw),&ec,ec_pin).is_err());
 assert!(inspect_empty_archive(&ip,&at,expected,&identity,&iraw,ipin,&ec,ec_pin).is_err());
 assert!(inspect_empty_archive(&empty,&at,expected,&identity,&iraw,ipin,&ec,[0x33;32]).is_err());
 // Fill an isolated archive with one authentic finality, one authentic succession
 // observation, and synthetic signed archived-attempt payloads for exact byte fill.
 let exactp=base.join("identified-exact-bytes");create_once(&exactp,&[]).unwrap();
 let mut xf=open_evidence(&exactp,true).unwrap();let mut xhead=ez.clone();let mut remaining=RAW_EVIDENCE_LIMIT;
 for kind in [EvidenceKind::Finality,EvidenceKind::Succession]{
 let (_,r,e)=examples.iter().find(|(k,_,_)|*k==kind).unwrap();
 let m=identified_archive_signing_message(&at,expected,&identity,&iraw,ipin,&xhead,kind,r,e).unwrap();
 let mut frame=raw_evidence_body(&at,expected,xbind,fg,&xhead,kind,r,e).unwrap();frame.extend(observer.sign(&m).to_bytes());xf.write_all(&frame).unwrap();remaining-=frame.len();xhead=EvidenceHead{count:xhead.count+1,tip:hash(&frame)};
 }
 while remaining>0{
 let mut size=remaining.min(RAW_EVIDENCE_MAX_FRAME);
 if remaining>size&&remaining-size<443{size-=443-(remaining-size);}
 let n=size-RAW_EVIDENCE_OVERHEAD;assert!(n>0);
 let evidence=vec![0x5a;n];
 let pc=((n-1)/ARCHIVED_ATTEMPT_WIDTH).min(ATTEMPT_LIMIT-1);
 let rr=InterruptionReceipt{binding:xbind,witness:xh,candidate:ph,prior:AttemptHead{count:pc as u64,tip:if pc==0{[0;32]}else{[0x44;32]}},report:ArchiveInterruptionReport{disposition:ArchiveInterruption::Conflicting,observed_bytes:n,observed_digest:hash(&evidence),candidate_bytes:n-pc*ARCHIVED_ATTEMPT_WIDTH}};
 let r=assemble_interruption_receipt(&at,expected,&rr,observer.sign(&interruption_signing_message(expected,&rr).unwrap()).to_bytes()).unwrap();
 let kind=EvidenceKind::ArchivedAttempt;
 let m=identified_archive_signing_message(&at,expected,&identity,&iraw,ipin,&xhead,kind,&r,&evidence).unwrap();
 let mut frame=raw_evidence_body(&at,expected,xbind,fg,&xhead,kind,&r,&evidence).unwrap();frame.extend(observer.sign(&m).to_bytes());assert_eq!(frame.len(),size);xf.write_all(&frame).unwrap();remaining-=size;xhead=EvidenceHead{count:xhead.count+1,tip:hash(&frame)};
 }
 xf.sync_all().unwrap();drop(xf);
 let xr=inspect_identified_archive(&exactp,&at,expected,&identity,&iraw,ipin,&xhead).unwrap();assert_eq!(xr.bytes,RAW_EVIDENCE_LIMIT);assert_eq!(xr.head.count,8);
 let (kind,r,e)=&examples[0];let m=identified_archive_signing_message(&at,expected,&identity,&iraw,ipin,&xhead,*kind,r,e).unwrap();
 assert!(retain_identified_archive(&exactp,&at,expected,&identity,&iraw,ipin,&xhead,*kind,r,e,observer.sign(&m).to_bytes()).is_err());
 assert_eq!(inspect_identified_archive(&exactp,&at,expected,&identity,&iraw,ipin,&xhead).unwrap(),xr);

 // Test both receipt widths against a nonempty identified predecessor.
 let killp=base.join("identified-kill");let baseline=std::fs::read(&ip).unwrap();create_once(&killp,&baseline).unwrap();
 for kind in [EvidenceKind::ArchivedAttempt,EvidenceKind::Succession]{
 let (_,r,e)=examples.iter().find(|(k,_,_)|*k==kind).unwrap();
 let m=identified_archive_signing_message(&at,expected,&identity,&iraw,ipin,&ih,kind,r,e).unwrap();let sig=observer.sign(&m).to_bytes();
 let mut frame=raw_evidence_body(&at,expected,xbind,fg,&ih,kind,r,e).unwrap();frame.extend(sig);let cpin=hash(&frame);
 let end=89+kind.receipt_width();let cuts=[0,44,89+kind.receipt_width()/2,end+e.len()/2,frame.len()-32,frame.len(),frame.len()];
 for (mode,n) in cuts.into_iter().enumerate(){
 std::fs::write(&killp,&baseline).unwrap();
 let cb=base.join(format!("identified-kill-{}-{mode}",kind.receipt_width()));std::fs::create_dir(&cb).unwrap();
 for (name,data) in [("constitution",expected.as_slice()),("identity",iraw.as_slice()),("pin",ipin.as_slice()),("tip",ih.tip.as_slice()),("receipt",r.as_slice()),("evidence",e.as_slice()),("signature",sig.as_slice())]{create_once(&cb.join(name),data).unwrap();}
 let mut child=std::process::Command::new(std::env::current_exe().unwrap()).args(["--exact","internal::tests::identified_termination_child","--nocapture"]).env("QUARTZ_G266_BASE",&base).env("QUARTZ_G266_CASE",&cb).env("QUARTZ_G266_MODE",mode.to_string()).env("QUARTZ_G266_CUT",n.to_string()).spawn().unwrap();
 let deadline=std::time::Instant::now()+std::time::Duration::from_secs(30);
 loop{if cb.join("ready").exists(){break}if let Some(st)=child.try_wait().unwrap(){panic!("identified child exited {st}")}if std::time::Instant::now()>=deadline{let _=child.kill();let _=child.wait();panic!("identified child timeout")}std::thread::sleep(std::time::Duration::from_millis(10));}
 child.kill().unwrap();assert_eq!(child.wait().unwrap().signal(),Some(9));
 let report=inspect_identified_interruption(&killp,&at,expected,&identity,&iraw,ipin,&ireport,kind,r,e,sig,cpin).unwrap();
 let mut observed=baseline.clone();observed.extend(&frame[..n]);assert_eq!(std::fs::read(&killp).unwrap(),observed);assert_eq!(report.observed_digest,hash(&observed));assert_eq!(report.candidate_bytes,n);
 assert_eq!(report.disposition,match mode{0=>ArchiveAppendDisposition::Absent,1=>ArchiveAppendDisposition::PartialHeader,2=>ArchiveAppendDisposition::PartialReceipt,3=>ArchiveAppendDisposition::PartialEvidence,4=>ArchiveAppendDisposition::PartialSignature,_=>ArchiveAppendDisposition::CompleteObserved});
 println!("G266 IDENTIFIED SIGKILL receipt={} mode={mode} bytes={n} disposition={:?}",kind.receipt_width(),report.disposition);
 }
 assert!(inspect_identified_interruption(&killp,&at,expected,&identity,&iraw,ipin,&ireport,kind,r,e,sig,[0x42;32]).is_err());
 let mut corrupt=baseline.clone();corrupt.extend(&frame[..44]);corrupt[baseline.len()]^=1;std::fs::write(&killp,&corrupt).unwrap();
 assert_eq!(inspect_identified_interruption(&killp,&at,expected,&identity,&iraw,ipin,&ireport,kind,r,e,sig,cpin).unwrap().disposition,ArchiveAppendDisposition::Conflicting);
 assert_eq!(std::fs::read(&killp).unwrap(),corrupt);
 }
 println!("G266 identified interruption: fourteen actual writer kills across both receipt widths; fixed prior, candidate pin, exact observed prefix and conflict preservation");

 println!("G265 exact mixed bytes: {} bytes, {} records; valid next record rejected, exact digest preserved; signed logical empty checkpoint qualified",xr.bytes,xr.head.count);

 println!("G263 identified archive: 13 mixed records, cross-role and foreign archive substitution rejected, 8192 mixed count fixture, byte-boundary arithmetic and oversized file rejection");

 println!("G262 mixed authority: fixed genesis, authenticated prior succession prefix, legacy-only finality source and re-signed foreign genesis rejection");
 println!("G261 mixed evidence: five succession observations appended to nine legacy records; exact legacy prefix, streaming parity, type substitution and torn record rejection");

 println!("G259 exhaustive raw succession: 625 observations, 623 incomplete lengths, six actual writer interruptions");

 println!("G258 raw succession interruption: all lengths, conflicting suffix and false candidate pin qualified without mutation");

 println!("G257 raw succession: two checkpoints retained; wrong genesis, stale head, no advance, torn and reordered checkpoints and raw prefix rollback rejected");
 }


 println!("G255 raw finality: exact byte capacity authenticated unanimously; duplicate signer, false byte highwater and fixed-pin substitution rejected; repinned alternate inventory accepted as negative control");

 println!("G254 exact authenticated byte capacity: {} bytes, {} records; six raw writer kills configured and executed",exact.bytes,exact.head.count);

 println!("G253 streaming replay: exact legacy parity, {} full-count records, byte-limit arithmetic and oversized file rejection; largest sample frame {}",cap.head.count,streamed.largest_frame);

 println!("G252 raw evidence: eight typed observations retained, altered bytes, wrong type, wrong genesis, stale head, torn record and oversized length rejected");

 println!("G251 all 759 nonempty finality fracture lengths plus absent and complete: 761 signed observations");
 let mut conflicting=original.clone();conflicting[760]^=1;std::fs::write(&flp,&conflicting).unwrap();assert_eq!(check_finality().disposition,FinalityInterruption::Conflicting);
 std::fs::write(&flp,&first).unwrap();
 // Instrument the actual finality writer in a child process with retained pins.
 for mode in 0..5{
 let cb=base.join(format!("finality-case-{mode}"));std::fs::create_dir(&cb).unwrap();
 for (name,data) in [("binding",xm.as_slice()),("candidate",second.as_slice()),("genesis",fg.as_slice()),("prior",one.tip.as_slice())]{create_once(&cb.join(name),data).unwrap();}
 let mut child=std::process::Command::new(std::env::current_exe().unwrap()).args(["--exact","internal::tests::finality_termination_child","--nocapture"]).env("QUARTZ_G250_BASE",&base).env("QUARTZ_G250_CASE",&cb).env("QUARTZ_G250_MODE",mode.to_string()).spawn().unwrap();
 let deadline=std::time::Instant::now()+std::time::Duration::from_secs(30);
 loop{if cb.join("ready").exists(){break}if let Some(st)=child.try_wait().unwrap(){panic!("finality child exited {st}")}if std::time::Instant::now()>=deadline{let _=child.kill();let _=child.wait();panic!("finality child timeout")}std::thread::sleep(std::time::Duration::from_millis(10));}
 child.kill().unwrap();assert_eq!(child.wait().unwrap().signal(),Some(9));
 let out=check_finality();assert_eq!(out.disposition,match mode{0=>FinalityInterruption::Absent,1=>FinalityInterruption::PartialFinality,2=>FinalityInterruption::PartialRegistryWitness,_=>FinalityInterruption::CompleteObserved});
 assert_eq!(hash(&std::fs::read(&flp).unwrap()),out.observed_digest);
 println!("G250 FINALITY SIGKILL mode={mode} disposition={:?} candidate_bytes={}",out.disposition,out.candidate_bytes);
 std::fs::write(&flp,&first).unwrap();
 }
 std::fs::write(&flp,&original).unwrap();
 println!("G250 inherited finality interruption: conflicting tail and five actual writer interruption boundaries");

 println!("G249 finality succession: two retained checkpoints, fixed genesis, stale replay, truncation, reversal and observation prefix rollback rejected");

 println!("G247 observation finality: duplicate witness and equal-count re-signed history rejected; coordinated finality repin negative control accepted");

 println!("G246 observation chain: five retained observations, stale head, foreign namespace, corrupted receipt, torn frame, truncation and reversal rejected");

 println!("G245 all 703 nonempty incomplete lengths plus absent and complete: 705 signed read-only observations");
 std::fs::write(&xp,&full).unwrap();
 // Spawn the actual archived writer with a pre-retained signed candidate.
 for mode in 0..6{
 let cb=base.join(format!("archived-case-{mode}"));std::fs::create_dir(&cb).unwrap();
 for (name,data) in [("binding",xm.as_slice()),("witness",xx.as_slice()),("checkpoint",advanced_raw.as_slice()),("endorsement",en.as_slice()),("signature",sn.as_slice())]{create_once(&cb.join(name),data).unwrap();}
 let mut child=std::process::Command::new(std::env::current_exe().unwrap()).args(["--exact","internal::tests::archived_termination_child","--nocapture"]).env("QUARTZ_G244_BASE",&base).env("QUARTZ_G244_CASE",&cb).env("QUARTZ_G244_MODE",mode.to_string()).spawn().unwrap();
 let deadline=std::time::Instant::now()+std::time::Duration::from_secs(30);
 loop{if cb.join("ready").exists(){break}if let Some(st)=child.try_wait().unwrap(){panic!("archived child exited {st}")}if std::time::Instant::now()>=deadline{let _=child.kill();let _=child.wait();panic!("archived child timeout")}std::thread::sleep(std::time::Duration::from_millis(10));}
 child.kill().unwrap();let status=child.wait().unwrap();assert_eq!(status.signal(),Some(9));
 let out=check();let want=match mode{0=>ArchiveInterruption::Absent,1=>ArchiveInterruption::PartialAuthorization,2=>ArchiveInterruption::PartialWitness,3|4=>ArchiveInterruption::ConsumedPending,_=>ArchiveInterruption::Retained};
 assert_eq!(out.disposition,want);
 let data=std::fs::read(&xp).unwrap();assert_eq!(hash(&data),out.observed_digest);
 println!("G244 ARCHIVED SIGKILL mode={mode} disposition={:?} candidate_bytes={}",out.disposition,out.candidate_bytes);
 // Fixture restoration between independent trials, never production repair.
 std::fs::write(&xp,&full).unwrap();if mode==5{let mut data=std::fs::read(&ep).unwrap();data.truncate(data.len()-ENDORSEMENT_RECORD_WIDTH);std::fs::write(&ep,data).unwrap();}
 }

 println!("G243 archived witness ancestry: two sequential pairs, wrong predecessor, corrupted witness, torn pair and reversed history qualified");

 println!("G242 witnessed mutation: wrong registry, legacy signature, wrong witness pin and replay rejected; bound attempt retained and inspected");

 println!("G239 bound registry: fixed attempt truncation, replacement identity and re-signed manifest rejected; coordinated trust replacement negative control retained");

 println!("G238 attempt consumption: invalid signature rejected, unchanged append consumes authority, stale and fresh retry denied, two successive registered appends");

 println!("G237 endorsement ambiguity: unchanged, partial, complete unconfirmed before/after sync, conflicting, detached and retained outcomes");

 println!("G236 retained snapshot: competing writer, receipt byte drift, identity substitution, alias rejection and exact append");

 println!("G235 authenticated prefix inheritance: publication and receipt advance accepted; stale intent, rollback and re-signed equal-count digest rejected");

 println!("G234 endorsement ledger: sequential epochs, stale head, duplicate, corruption, truncation and partial frame checks");

 println!("G233 unanimous endorsement: missing, duplicate, stale, divergent, wrong context and malformed frame rejected");
 }

 let mut corrupt=persisted.clone();corrupt[48]^=1;assert!(inspect_checkpoint_restart(&gd,&rp,&at,&ikv,&rv,expected,&corrupt,checkpoint_hash).is_err());
 assert!(inspect_checkpoint_restart(&gd,&rp,&at,&ikv,&rv,expected,&persisted,[0;32]).is_err());
 assert_eq!(report.disposition,if stage==8||stage==2||stage==4{RestartDisposition::MissingReceipt}else{RestartDisposition::UnacknowledgedReceipt});
 assert_eq!(before,[std::fs::read(gd.join("sessions.bin")).unwrap(),std::fs::read(gd.join("custody.bin")).unwrap(),std::fs::read(gd.join("intents.bin")).unwrap(),std::fs::read(&rp).unwrap()]);

 // Adversarial replacement under genuine fixture keys, against the fixed pre-launch digest.
 if stage==7{
 let stale=RestartCheckpoint{intent:pin_intents(&at,&ikv,&[],|m|ik.sign(m).to_bytes()).unwrap(),published:tip0,published_minimum:0,receipt:ReceiptHead{count:0,tip:[0;32]}};
 let stale_raw=sign_restart_checkpoint(&at,&ikv,&rv,expected,&stale,|m|root.sign(m).to_bytes()).unwrap();
 assert!(decode_restart_checkpoint(&at,&ikv,&rv,expected,&stale_raw,hash(&stale_raw)).is_ok());
 assert!(inspect_checkpoint_restart(&gd,&rp,&at,&ikv,&rv,expected,&stale_raw,checkpoint_hash).is_err());
 // Authentic stale checkpoint still cannot explain the observed successor inventory.
 assert!(inspect_checkpoint_restart(&gd,&rp,&at,&ikv,&rv,expected,&stale_raw,hash(&stale_raw)).is_err());
 let mut altered=before[2].clone();
 // Change the claimed intent digest and sign both checkpoint layers. The altered ledger itself is not valid.
 altered[0]^=1;
 let digest=hash(&altered);
 let altered_pin=IntentPin{count:1,digest,signature:ik.sign(&intent_anchor_message(&at,&ikv,1,digest).unwrap()).to_bytes()};
 let replacement=RestartCheckpoint{intent:altered_pin,published:tip0,published_minimum:0,receipt:ReceiptHead{count:0,tip:[0;32]}};
 let replacement_raw=sign_restart_checkpoint(&at,&ikv,&rv,expected,&replacement,|m|root.sign(m).to_bytes()).unwrap();
 assert!(decode_restart_checkpoint(&at,&ikv,&rv,expected,&replacement_raw,hash(&replacement_raw)).is_ok());
 assert!(inspect_checkpoint_restart(&gd,&rp,&at,&ikv,&rv,expected,&replacement_raw,checkpoint_hash).is_err());
 assert!(inspect_checkpoint_restart(&gd,&rp,&at,&ikv,&rv,expected,&replacement_raw,hash(&replacement_raw)).is_err());
 // Coordinated root-signed receipt/publication repinning over unchanged valid transaction bytes.
 let alternate_head=replay_receipts(&at,expected,&before[3]).unwrap();
 let coordinated=RestartCheckpoint{intent:pin_intents(&at,&ikv,&before[2],|m|ik.sign(m).to_bytes()).unwrap(),published:tip1,published_minimum:1,receipt:alternate_head};
 let coordinated_raw=sign_restart_checkpoint(&at,&ikv,&rv,expected,&coordinated,|m|root.sign(m).to_bytes()).unwrap();
 assert!(decode_restart_checkpoint(&at,&ikv,&rv,expected,&coordinated_raw,hash(&coordinated_raw)).is_ok());
 assert!(inspect_checkpoint_restart(&gd,&rp,&at,&ikv,&rv,expected,&coordinated_raw,checkpoint_hash).is_err());
 // Explicit negative control: replacing the trusted digest changes the authority boundary.
 assert_eq!(inspect_checkpoint_restart(&gd,&rp,&at,&ikv,&rv,expected,&coordinated_raw,hash(&coordinated_raw)).unwrap().disposition,RestartDisposition::Authenticated);
 let foreign=[0xA5;32];assert_ne!(foreign,expected);
 let foreign_raw=sign_restart_checkpoint(&at,&ikv,&rv,foreign,&coordinated,|m|root.sign(m).to_bytes()).unwrap();
 assert!(decode_restart_checkpoint(&at,&ikv,&rv,foreign,&foreign_raw,hash(&foreign_raw)).is_ok());
 assert!(decode_restart_checkpoint(&at,&ikv,&rv,expected,&foreign_raw,hash(&foreign_raw)).is_err());
 assert!(inspect_checkpoint_restart(&gd,&rp,&at,&ikv,&rv,foreign,&foreign_raw,hash(&foreign_raw)).is_err());
 let mut unsigned=coordinated_raw.clone();unsigned[287]^=1;
 assert!(decode_restart_checkpoint(&at,&ikv,&rv,expected,&unsigned,hash(&unsigned)).is_err());
 println!("G231 fixed-pin adversarial checks: stale, altered digest, coordinated repin, foreign constitution, bad signature; repinned negative control authenticated");
 }

 println!("PREPINNED SIGKILL stage={stage} disposition={:?} bytes={:?}",report.disposition,before.iter().map(Vec::len).collect::<Vec<_>>());
 std::fs::remove_dir_all(base).unwrap();
 }

 for f in [p,q,l,a]{std::fs::remove_file(f).unwrap();}

 }

 // Fresh test process enters the production guard, then blocks at a selected
 // boundary until its parent terminates it with Child::kill (SIGKILL on Unix).

 #[test]
 fn archived_termination_child(){
 let Ok(base)=std::env::var("QUARTZ_G244_BASE")else{return};
 let base=std::path::PathBuf::from(base);let cb=std::path::PathBuf::from(std::env::var("QUARTZ_G244_CASE").unwrap());let mode:u8=std::env::var("QUARTZ_G244_MODE").unwrap().parse().unwrap();
 let gd=base.join("lineage");let rp=base.join("receipts");let ep=base.join("endorsement-ledger");let xp=base.join("attempts-archived");
 let(p,k,s,_j,jp,ap)=fixture("g244-child");drop(s);std::fs::remove_file(p).unwrap();
 let ja=k[4].verifying_key();let aa=k[5].verifying_key();
 let observer=SigningKey::from_bytes(&[7;32]);let authority=SigningKey::from_bytes(&[8;32]);let anchor=SigningKey::from_bytes(&[9;32]);let custodian=SigningKey::from_bytes(&[10;32]);let ik=SigningKey::from_bytes(&[11;32]);let root=SigningKey::from_bytes(&[12;32]);
 let t=Trust{witnesses:[k[0].verifying_key(),k[1].verifying_key(),k[2].verifying_key()],ledger:[7;32],genesis:[8;32],writer:k[3].verifying_key(),journal_authority:&ja,journal_pin:&jp,journal_minimum:2,archive_authority:&aa,archive_pin:&ap,archive_minimum:3};
 let at=ArchiveTrust{observer:observer.verifying_key(),authority:authority.verifying_key(),trust:&t,anchor:anchor.verifying_key(),custodian:custodian.verifying_key()};
 let ikv=ik.verifying_key();let rv=root.verifying_key();let expected=hash(&std::fs::read(gd.join("constitution.bin")).unwrap()[10..]);
 let read=|n:&str|std::fs::read(cb.join(n)).unwrap();let binding=read("binding");let w=read("witness");let cp=read("checkpoint");let e=read("endorsement");let sig=read("signature").try_into().unwrap();
 let pin=RegistryWitnessPin{binding:hash(&binding),attempt:AttemptHead{count:u64::from_be_bytes(w[72..80].try_into().unwrap()),tip:w[80..112].try_into().unwrap()},endorsement:EndorsementHead{epoch:u64::from_be_bytes(w[112..120].try_into().unwrap()),tip:w[120..152].try_into().unwrap()},epoch:u64::from_be_bytes(w[152..160].try_into().unwrap()),predecessor:w[160..192].try_into().unwrap()};
 let park=||->io::Result<()>{std::fs::write(cb.join("ready"),[mode])?;loop{std::thread::park();}};
 let stop=|stage:u8|->io::Result<()>{if (mode==0&&stage==0)||(mode==3&&stage==1)||(mode==4&&stage==2)||(mode==5&&stage==5){park()?}Ok(())};
 archived_interrupt_inner(&gd,&rp,&ep,&xp,&at,&ikv,&rv,expected,&binding,&pin,&w,hash(&w),&cp,&e,sig,stop,|f,r|{if mode==1||mode==2{f.write_all(&r[..if mode==1{160}else{512}])?;park()?;}f.write_all(r)}).unwrap();
 panic!("archived termination boundary not reached");
 }


 #[test]
 fn finality_termination_child(){
 let Ok(base)=std::env::var("QUARTZ_G250_BASE")else{return};
 let base=std::path::PathBuf::from(base);let cb=std::path::PathBuf::from(std::env::var("QUARTZ_G250_CASE").unwrap());let mode:u8=std::env::var("QUARTZ_G250_MODE").unwrap().parse().unwrap();
 let gd=base.join("lineage");let rp=base.join("receipts");let ep=base.join("endorsement-ledger");let xp=base.join("attempts-archived");let op=base.join("interruption-observations");let flp=base.join("finality-succession");
 let(p,k,s,_j,jp,ap)=fixture("g250-child");drop(s);std::fs::remove_file(p).unwrap();
 let ja=k[4].verifying_key();let aa=k[5].verifying_key();
 let observer=SigningKey::from_bytes(&[7;32]);let authority=SigningKey::from_bytes(&[8;32]);let anchor=SigningKey::from_bytes(&[9;32]);let custodian=SigningKey::from_bytes(&[10;32]);let ik=SigningKey::from_bytes(&[11;32]);let root=SigningKey::from_bytes(&[12;32]);
 let t=Trust{witnesses:[k[0].verifying_key(),k[1].verifying_key(),k[2].verifying_key()],ledger:[7;32],genesis:[8;32],writer:k[3].verifying_key(),journal_authority:&ja,journal_pin:&jp,journal_minimum:2,archive_authority:&aa,archive_pin:&ap,archive_minimum:3};
 let at=ArchiveTrust{observer:observer.verifying_key(),authority:authority.verifying_key(),trust:&t,anchor:anchor.verifying_key(),custodian:custodian.verifying_key()};
 let ikv=ik.verifying_key();let rv=root.verifying_key();let expected=hash(&std::fs::read(gd.join("constitution.bin")).unwrap()[10..]);
 let read=|n:&str|std::fs::read(cb.join(n)).unwrap();let binding=read("binding");let candidate=read("candidate");let genesis=read("genesis").try_into().unwrap();let head=FinalityHead{count:1,tip:read("prior").try_into().unwrap()};
 let park=||->io::Result<()>{std::fs::write(cb.join("ready"),[mode])?;loop{std::thread::park();}};
 let stop=|stage:u8|->io::Result<()>{if (mode==0&&stage==0)||(mode==3&&stage==1)||(mode==4&&stage==2){park()?}Ok(())};
 finality_succession_hook(&gd,&rp,&ep,&xp,&op,&flp,&at,&ikv,&rv,expected,&binding,hash(&binding),genesis,&head,Some(&candidate),stop,|f,r|{if mode==1||mode==2{f.write_all(&r[..if mode==1{188}else{568}])?;park()?;}f.write_all(r)}).unwrap();
 panic!("finality termination boundary not reached");
 }


 // Isolated fixture trust; all keys deliberately remain common-custody.

 #[test]
 fn raw_succession_termination_child(){
 let Ok(mode)=std::env::var("QUARTZ_G259_MODE")else{return};let mode:u8=mode.parse().unwrap();
 let base=std::path::PathBuf::from(std::env::var("QUARTZ_G259_BASE").unwrap());let cb=std::path::PathBuf::from(std::env::var("QUARTZ_G259_CASE").unwrap());
 let read=|n:&str|std::fs::read(cb.join(n)).unwrap();let c=read("constitution").try_into().unwrap();let b=read("binding").try_into().unwrap();let g=read("genesis").try_into().unwrap();let pin=read("pin").try_into().unwrap();let prior=RawSuccessionHead{count:1,tip:read("prior").try_into().unwrap()};let candidate=read("candidate");
 let park=||->io::Result<()>{std::fs::write(cb.join("ready"),[mode])?;loop{std::thread::park();}};
 raw_child_context(|t,_|{
 let stop=|stage:u8|->io::Result<()>{if (mode==0&&stage==0)||(mode==4&&stage==1)||(mode==5&&stage==2){park()?}Ok(())};
 raw_succession_hook(&base.join("raw-interruption-evidence"),&base.join("raw-finality-succession"),t,c,b,g,pin,&prior,Some(&candidate),stop,|f,raw|{if (1..=3).contains(&mode){let n=match mode{1=>24,2=>240,_=>528};f.write_all(&raw[..n])?;park()?;}f.write_all(raw)}).unwrap();
 panic!("succession interruption boundary not reached");
 });
 }


 #[test]
 fn identified_termination_child(){
 let Ok(mode)=std::env::var("QUARTZ_G266_MODE")else{return};let mode:u8=mode.parse().unwrap();let cut:usize=std::env::var("QUARTZ_G266_CUT").unwrap().parse().unwrap();
 let base=std::path::PathBuf::from(std::env::var("QUARTZ_G266_BASE").unwrap());let cb=std::path::PathBuf::from(std::env::var("QUARTZ_G266_CASE").unwrap());
 let read=|n:&str|std::fs::read(cb.join(n)).unwrap();let c=read("constitution").try_into().unwrap();let iraw=read("identity");let pin=read("pin").try_into().unwrap();let head=EvidenceHead{count:13,tip:read("tip").try_into().unwrap()};let receipt=read("receipt");let evidence=read("evidence");let sig=read("signature").try_into().unwrap();
 let p=MixedArchiveIdentity{archive:iraw[40..72].try_into().unwrap(),binding:iraw[72..104].try_into().unwrap(),genesis:iraw[104..136].try_into().unwrap(),succession_genesis:iraw[136..168].try_into().unwrap()};
 let kind=if receipt.len()==321{EvidenceKind::Succession}else{EvidenceKind::ArchivedAttempt};
 let park=||->io::Result<()>{std::fs::write(cb.join("ready"),[mode])?;loop{std::thread::park();}};
 raw_child_context(|t,_|{
 verify_mixed_identity(t,c,&p,&iraw,pin).unwrap();
 let stop=|stage:u8|->io::Result<()>{if (mode==0&&stage==0)||(mode==5&&stage==1)||(mode==6&&stage==2){park()?}Ok(())};
 retain_mixed_hook(&base.join("identified-kill"),t,c,p.binding,p.genesis,&head,kind,&receipt,&evidence,sig,Some(MixedEvidencePolicy{succession_genesis:p.succession_genesis,archive_pin:Some(pin)}),stop,|f,raw|{if (1..=4).contains(&mode){f.write_all(&raw[..cut])?;park()?;}f.write_all(raw)}).unwrap();
 panic!("identified interruption boundary not reached");
 });
 }

 fn raw_child_context(run:impl FnOnce(&ArchiveTrust<'_>,&SigningKey)){
 let(p,k,s,_j,jp,ap)=fixture("g254-child");drop(s);std::fs::remove_file(p).unwrap();
 let ja=k[4].verifying_key();let aa=k[5].verifying_key();
 let observer=SigningKey::from_bytes(&[7;32]);let authority=SigningKey::from_bytes(&[8;32]);let anchor=SigningKey::from_bytes(&[9;32]);let custodian=SigningKey::from_bytes(&[10;32]);
 let t=Trust{witnesses:[k[0].verifying_key(),k[1].verifying_key(),k[2].verifying_key()],ledger:[7;32],genesis:[8;32],writer:k[3].verifying_key(),journal_authority:&ja,journal_pin:&jp,journal_minimum:2,archive_authority:&aa,archive_pin:&ap,archive_minimum:3};
 let at=ArchiveTrust{observer:observer.verifying_key(),authority:authority.verifying_key(),trust:&t,anchor:anchor.verifying_key(),custodian:custodian.verifying_key()};run(&at,&observer);
 }
 #[test]
 fn raw_benchmark_child(){
 let Ok(mode)=std::env::var("QUARTZ_G254_MODE")else{return};
 let base=std::path::PathBuf::from(std::env::var("QUARTZ_G254_BASE").unwrap());let cb=std::path::PathBuf::from(std::env::var("QUARTZ_G254_CASE").unwrap());
 let read=|n:&str|std::fs::read(cb.join(n)).unwrap();let c=read("constitution").try_into().unwrap();let b=read("binding").try_into().unwrap();let g=read("genesis").try_into().unwrap();let h=EvidenceHead{count:6,tip:read("tip").try_into().unwrap()};
 raw_child_context(|t,_|{
 let path=base.join("raw-exact-byte-capacity");let now=std::time::Instant::now();
 if mode=="legacy"{
 let mut f=open_evidence(&path,false).unwrap();f.try_lock_shared().unwrap();let bytes=read_bounded(&mut f,RAW_EVIDENCE_LIMIT).unwrap();
 assert_eq!(replay_raw_evidence(t,c,b,g,&bytes).unwrap(),h);assert_eq!(read_bounded(&mut f,RAW_EVIDENCE_LIMIT).unwrap(),bytes);attempt_attached(&path,&f).unwrap();
 }else{assert_eq!(inspect_raw_evidence_stream(&path,t,c,b,g,&h).unwrap().bytes,RAW_EVIDENCE_LIMIT);}
 let elapsed=now.elapsed().as_secs_f64()*1000.0;let status=std::fs::read_to_string("/proc/self/status").unwrap();
 let hwm=status.lines().find(|s|s.starts_with("VmHWM:")).unwrap();println!("G254 BENCH mode={mode} elapsed_ms={elapsed:.3} {hwm}");
 });
 }
 #[test]
 fn raw_termination_child(){
 let Ok(mode)=std::env::var("QUARTZ_G254_MODE")else{return};let mode:u8=mode.parse().unwrap();
 let base=std::path::PathBuf::from(std::env::var("QUARTZ_G254_BASE").unwrap());let cb=std::path::PathBuf::from(std::env::var("QUARTZ_G254_CASE").unwrap());
 let read=|n:&str|std::fs::read(cb.join(n)).unwrap();let c=read("constitution").try_into().unwrap();let b=read("binding").try_into().unwrap();let g=read("genesis").try_into().unwrap();let r=read("receipt");let e=read("evidence");let sig=read("signature").try_into().unwrap();
 let park=||->io::Result<()>{std::fs::write(cb.join("ready"),[mode])?;loop{std::thread::park();}};
 raw_child_context(|t,_|{
 let stop=|stage:u8|->io::Result<()>{if (mode==0&&stage==0)||(mode==4&&stage==1)||(mode==5&&stage==2){park()?}Ok(())};
 retain_raw_evidence_hook(&base.join("raw-kill"),t,c,b,g,&EvidenceHead{count:0,tip:[0;32]},EvidenceKind::ArchivedAttempt,&r,&e,sig,stop,|f,raw|{if (1..=3).contains(&mode){let n=match mode{1=>44,2=>200,_=>378+e.len()/2};f.write_all(&raw[..n])?;park()?;}f.write_all(raw)}).unwrap();
 panic!("raw termination boundary not reached");
 });
 }

 #[test]
 fn termination_child(){
 let Ok(base)=std::env::var("QUARTZ_G229_CASE")else{return};
 let stage:u8=std::env::var("QUARTZ_G229_STAGE").unwrap().parse().unwrap();
 let base=std::path::PathBuf::from(base);let gd=base.join("lineage");let rp=base.join("receipts");
 let(p,k,s,_j,jp,ap)=fixture("g229-child");drop(s);std::fs::remove_file(&p).unwrap();
 let ja=k[4].verifying_key();let aa=k[5].verifying_key();
 let observer=SigningKey::from_bytes(&[7;32]);let authority=SigningKey::from_bytes(&[8;32]);let anchor=SigningKey::from_bytes(&[9;32]);let custodian=SigningKey::from_bytes(&[10;32]);
 let ik=SigningKey::from_bytes(&[11;32]);let root=SigningKey::from_bytes(&[12;32]);
 let t=Trust{witnesses:[k[0].verifying_key(),k[1].verifying_key(),k[2].verifying_key()],ledger:[7;32],genesis:[8;32],writer:k[3].verifying_key(),journal_authority:&ja,journal_pin:&jp,journal_minimum:2,archive_authority:&aa,archive_pin:&ap,archive_minimum:3};
 let trust=ArchiveTrust{observer:observer.verifying_key(),authority:authority.verifying_key(),trust:&t,anchor:anchor.verifying_key(),custodian:custodian.verifying_key()};
 let ikv=ik.verifying_key();let rv=root.verifying_key();
 let envelope=std::fs::read(gd.join("constitution.bin")).unwrap();
 let expected=hash(&envelope[10..]);let c=decode_constitution(&envelope,&trust,&ikv,&rv,expected).unwrap();
 let p0=pin_intents(&trust,&ikv,&[],|m|ik.sign(m).to_bytes()).unwrap();
 let sf:[u8;257]=std::fs::read(base.join("session-frame")).unwrap().try_into().unwrap();
 let af:[u8;200]=std::fs::read(base.join("custody-frame")).unwrap().try_into().unwrap();
 let mut archive=std::fs::read(gd.join("custody.bin")).unwrap();archive.extend(af);let next=custody_digest(&decode_custody(&archive).unwrap()[1].receipt);
 let zero=ReceiptHead{count:0,tip:[0;32]};
 let opened=ReconciledDirectory::open(&gd,&rp,trust,ikv,rv,expected,&p0,0,c.initial_custody,0,&zero).unwrap();
 let pending=opened.prepare(&p0,0,c.initial_custody,0,&zero,sf,af,next,|m|authority.sign(m).to_bytes()).unwrap();
 let raw=std::fs::read(base.join("checkpoint")).unwrap();
 let cp=decode_restart_checkpoint(&ArchiveTrust{observer:observer.verifying_key(),authority:authority.verifying_key(),trust:&t,anchor:anchor.verifying_key(),custodian:custodian.verifying_key()},&ikv,&rv,expected,&raw,hash(&raw)).unwrap();
 let pin=cp.intent;
 let stop=|n:u8|->io::Result<()>{if n==stage{std::fs::write(base.join("ready"),[n])?;loop{std::thread::park();}}Ok(())};
 if stage==8{stop(8).unwrap();}
 pending.commit_retain_inner(&pin,|m|observer.sign(m).to_bytes(),stop).unwrap();
 let _=std::fs::remove_file(p);
 panic!("termination boundary was not reached");
 }

}

}
pub use internal::{ArchiveAppendDisposition,ArchiveAppendReport,inspect_identified_interruption,EMPTY_ARCHIVE_CHECKPOINT_WIDTH,empty_archive_message,assemble_empty_archive,inspect_empty_archive,identified_archive_signing_message,inspect_identified_archive,retain_identified_archive,MIXED_ARCHIVE_ID_WIDTH,MixedArchiveIdentity,mixed_identity_message,assemble_mixed_identity,verify_mixed_identity,MixedEvidencePolicy,inspect_mixed_evidence,retain_mixed_evidence,RAW_SUCCESSION_EVIDENCE_OVERHEAD,RAW_SUCCESSION_RECEIPT_WIDTH,RawSuccessionReceipt,succession_receipt_signing_message,assemble_succession_receipt,verify_succession_receipt,observe_signed_succession_interruption,RawSuccessionInterruption,RawSuccessionInterruptionReport,inspect_raw_succession_interruption,RAW_SUCCESSION_WIDTH,RAW_SUCCESSION_LIMIT,RawSuccessionHead,raw_succession_messages,assemble_raw_successor,inspect_raw_succession,retain_raw_successor,RAW_FINALITY_WIDTH,RawEvidenceFinality,raw_finality_messages,assemble_raw_finality,verify_raw_finality,inspect_raw_finality,RAW_EVIDENCE_MAX_FRAME,EvidenceReplay,inspect_raw_evidence_stream,RAW_EVIDENCE_LIMIT,RAW_EVIDENCE_COUNT_LIMIT,RAW_EVIDENCE_OVERHEAD,EvidenceKind,EvidenceHead,raw_evidence_signing_message,inspect_raw_evidence,retain_raw_evidence,FINALITY_INTERRUPTION_RECEIPT_WIDTH,FinalityInterruptionReceipt,finality_interruption_signing_message,assemble_finality_interruption_receipt,verify_finality_interruption_receipt,observe_signed_finality_interruption,FinalityInterruption,FinalityInterruptionReport,inspect_finality_interruption,FINALITY_SUCCESSION_WIDTH,FINALITY_SUCCESSION_LIMIT,FinalityHead,inspect_finality_succession,retain_finality_successor,OBSERVATION_FINALITY_WIDTH,ObservationFinality,observation_finality_messages,assemble_observation_finality,verify_observation_finality,inspect_finalized_observations,OBSERVATION_CHAIN_WIDTH,OBSERVATION_CHAIN_LIMIT,ObservationHead,observation_chain_signing_message,inspect_observation_chain,retain_observation_receipt,INTERRUPTION_RECEIPT_WIDTH,InterruptionReceipt,interruption_signing_message,assemble_interruption_receipt,verify_interruption_receipt,observe_signed_interruption,ArchiveInterruption,ArchiveInterruptionReport,inspect_archived_interruption,ARCHIVED_ATTEMPT_WIDTH,reconcile_archived_endorsement,inspect_archived_attempts,WITNESSED_ATTEMPT_WIDTH,witnessed_attempt_signing_message,REGISTRY_WITNESS_WIDTH,RegistryWitnessPin,registry_witness_messages,assemble_registry_witness,verify_registry_witness,inspect_witnessed_registry,REGISTRY_BINDING_WIDTH,RegistryBinding,registry_signing_message,assemble_registry_binding,capture_registry_binding,ATTEMPT_WIDTH,ATTEMPT_LIMIT,AttemptHead,AttemptPin,RegisteredObservation,attempt_signing_message,inspect_attempts,EndorsementDisposition,EndorsementObservation,inspect_owned_endorsements,ENDORSEMENT_RECORD_WIDTH,ENDORSEMENT_LIMIT,EndorsementHead,ENDORSEMENT_WIDTH,EndorsementPin,endorsement_messages,assemble_endorsement,verify_endorsement,inspect_endorsed_restart,CHECKPOINT_WIDTH,RestartCheckpoint,sign_restart_checkpoint,decode_restart_checkpoint,inspect_checkpoint_restart,RestartDisposition,RestartReport,inspect_restart,RetentionOutcome,ReconciledDirectory,RECEIPT_WIDTH,RECEIPT_LIMIT,ReceiptHead,retain_receipt,inspect_receipts,ObjectReceipt,WriteDisposition,ProvisionState,provision_genesis,inspect_genesis,ENVELOPE_WIDTH,encode_constitution,decode_constitution,Constitution,constitution_digest,sign_constitution,Hash,Anchor,JournalPin,Trust,Observation,SignedObservation,SessionPin,CustodyReceipt,CustodyEntry,ChainReport,ArchiveTrust,TransactionIntent,RecoveryClass,IntentPin,Pending,observe_pair,replay_custody,encode_custody,decode_custody,recover_archive,classify_transaction,encode_intent,decode_intent,pin_intents,recover_anchored_intents,receipt_digest,session_pin_message,genesis_custody_message};
