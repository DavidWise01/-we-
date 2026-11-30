//! G196 checkpointed recovery; G195 record format retained. .dlw
use sha2::{Digest as ShaDigest,Sha256};
use ed25519_dalek::{Signature as EdSignature, VerifyingKey};
use std::{fs::{File,OpenOptions},io::{self,Read,Write,Seek,SeekFrom},path::Path};
type Digest=[u8;32];
type Signature=[u8;64];
const WIDTH:usize=129;
const LIMIT:usize=128;
fn bad()->io::Error{io::Error::new(io::ErrorKind::InvalidData,"journal admission denied")}
#[derive(Clone,Debug)]
pub struct Checkpoint { pub records:u16, pub digest:Digest, pub signature:Signature }
fn prefix(ledger:Digest,genesis:Digest,key:&VerifyingKey,bytes:&[u8])->Digest{
 let mut h=Sha256::new();h.update(b"QUARTZ/G196/PREFIX\0");h.update(ledger);h.update(genesis);h.update(key.as_bytes());h.update(bytes);h.finalize().into()
}
fn checkpoint_message(ledger:Digest,genesis:Digest,key:&VerifyingKey,records:u16,digest:Digest)->Vec<u8>{
 let mut m=b"QUARTZ/G196/CHECKPOINT\0".to_vec();m.extend(ledger);m.extend(genesis);m.extend(key.as_bytes());m.extend(records.to_be_bytes());m.extend(digest);m
}
pub struct Journal{file:File,ledger:Digest,head:Digest,count:usize,pending:Option<Digest>,poisoned:bool,key:VerifyingKey,genesis:Digest}
fn message(ledger:Digest,index:usize,row:&[u8])->Vec<u8>{
 let mut m=b"QUARTZ/G195\0".to_vec();m.extend(ledger);m.extend((index as u64).to_be_bytes());m.extend(row);m
}
impl Journal{
 pub fn open(path:&Path,ledger:Digest,genesis:Digest,key:VerifyingKey,anchor_key:&VerifyingKey,pin:&Checkpoint,minimum:u16)->io::Result<Self>{
  if ledger==[0;32]||genesis==[0;32]{return Err(bad())}
  let mut file=OpenOptions::new().read(true).append(true).open(path)?;
  file.try_lock().map_err(io::Error::from)?;
  file.seek(SeekFrom::Start(0))?;
  let mut bytes=Vec::new();(&mut file).take((2*LIMIT*WIDTH+1) as u64).read_to_end(&mut bytes)?;
  if bytes.len()>2*LIMIT*WIDTH||bytes.len()%WIDTH!=0{return Err(bad())}
  let n=usize::from(pin.records);
  if pin.records<minimum || n>2*LIMIT || bytes.len()<n*WIDTH || prefix(ledger,genesis,&key,&bytes[..n*WIDTH])!=pin.digest || anchor_key.verify_strict(&checkpoint_message(ledger,genesis,&key,pin.records,pin.digest),&EdSignature::from_bytes(&pin.signature)).is_err(){return Err(bad())}
  let mut j=Self{file,ledger,head:genesis,count:0,pending:None,poisoned:false,key,genesis};
  for (i,r) in bytes.chunks_exact(WIDTH).enumerate(){
   let sig:Signature=r[65..].try_into().map_err(|_|bad())?;
   if j.key.verify_strict(&message(ledger,i,&r[..65]),&EdSignature::from_bytes(&sig)).is_err(){return Err(bad())}
   let prev:Digest=r[1..33].try_into().map_err(|_|bad())?;
   let next:Digest=r[33..65].try_into().map_err(|_|bad())?;
   if prev!=j.head||next==prev||next==[0;32]{return Err(bad())}
   match(r[0],j.pending){
    (1,None) if j.count<LIMIT=>j.pending=Some(next),
    (2,Some(p)) if p==next=>{j.head=next;j.count+=1;j.pending=None;},
    (3,Some(p)) if p==next=>{j.count+=1;j.pending=None;},
    _=>return Err(bad())
   }
  }
  Ok(j)
 }
 pub fn head(&self)->Digest{self.head}
 pub fn pending(&self)->Option<Digest>{self.pending}
 fn append(&mut self,kind:u8,next:Digest,sign:&impl Fn(&[u8])->Signature)->io::Result<()>{
  let mut row=[0;WIDTH];row[0]=kind;row[1..33].copy_from_slice(&self.head);row[33..65].copy_from_slice(&next);
  let msg=message(self.ledger,2*self.count+usize::from(kind!=1),&row[..65]);
  let sig=sign(&msg);if self.key.verify_strict(&msg,&EdSignature::from_bytes(&sig)).is_err(){return Err(bad())}row[65..].copy_from_slice(&sig);
  self.file.write_all(&row)?;self.file.sync_all()
 }
 pub fn commit(&mut self,expected:Digest,next:Digest,sign:impl Fn(&[u8])->Signature)->io::Result<()>{
  if self.poisoned||self.pending.is_some()||expected!=self.head||next==expected||next==[0;32]||self.count>=LIMIT{return Err(bad())}
  self.poisoned=true;
  self.append(1,next,&sign)?;self.pending=Some(next);
  self.append(2,next,&sign)?;self.head=next;self.pending=None;self.count+=1;self.poisoned=false;Ok(())
 }
 pub fn abort_pending(&mut self,expected:Digest,next:Digest,sign:impl Fn(&[u8])->Signature)->io::Result<()> {
  if self.poisoned||self.head!=expected||self.pending!=Some(next)||self.count>=LIMIT{return Err(bad())}
  self.poisoned=true;self.append(3,next,&sign)?;self.pending=None;self.count+=1;self.poisoned=false;Ok(())
 }
 pub fn checkpoint(&mut self,sign:impl Fn(&[u8])->Signature)->io::Result<Checkpoint>{
  if self.poisoned{return Err(bad())}
  self.file.seek(SeekFrom::Start(0))?;let mut bytes=Vec::new();(&mut self.file).take((2*LIMIT*WIDTH+1) as u64).read_to_end(&mut bytes)?;
  let n=2*self.count+usize::from(self.pending.is_some());if bytes.len()!=n*WIDTH{return Err(bad())}
  let digest=prefix(self.ledger,self.genesis,&self.key,&bytes);let records=n as u16;
  Ok(Checkpoint{records,digest,signature:sign(&checkpoint_message(self.ledger,self.genesis,&self.key,records,digest))})
 }
}

#[cfg(test)]
mod tests{
 use super::*;
 use ed25519_dalek::{Signer,SigningKey};
 fn fixture(n:&str)->std::path::PathBuf{let p=std::env::temp_dir().join(format!("g196-{}-{}",std::process::id(),n));File::create(&p).unwrap();p}
 fn keys()->(SigningKey,SigningKey){(SigningKey::from_bytes(&[42;32]),SigningKey::from_bytes(&[43;32]))}
 fn genesis(k:&SigningKey,a:&SigningKey)->Checkpoint{let d=prefix([7;32],[1;32],&k.verifying_key(),&[]);Checkpoint{records:0,digest:d,signature:a.sign(&checkpoint_message([7;32],[1;32],&k.verifying_key(),0,d)).to_bytes()}}
 fn open(p:&Path,k:&SigningKey,a:&SigningKey,c:&Checkpoint,min:u16)->io::Result<Journal>{Journal::open(p,[7;32],[1;32],k.verifying_key(),&a.verifying_key(),c,min)}
 #[test]fn rollback(){let p=fixture("rollback");let(k,a)=keys();let mut j=open(&p,&k,&a,&genesis(&k,&a),0).unwrap();j.commit([1;32],[2;32],|m|k.sign(m).to_bytes()).unwrap();let c=j.checkpoint(|m|a.sign(m).to_bytes()).unwrap();drop(j);assert!(open(&p,&k,&a,&c,2).is_ok());OpenOptions::new().write(true).open(&p).unwrap().set_len(0).unwrap();assert!(open(&p,&k,&a,&c,2).is_err());assert!(open(&p,&k,&a,&genesis(&k,&a),2).is_err());std::fs::remove_file(p).unwrap();}
 #[test]fn extension(){let p=fixture("extension");let(k,a)=keys();let mut j=open(&p,&k,&a,&genesis(&k,&a),0).unwrap();j.commit([1;32],[2;32],|m|k.sign(m).to_bytes()).unwrap();let c=j.checkpoint(|m|a.sign(m).to_bytes()).unwrap();j.commit([2;32],[3;32],|m|k.sign(m).to_bytes()).unwrap();drop(j);assert_eq!(open(&p,&k,&a,&c,2).unwrap().head(),[3;32]);std::fs::remove_file(p).unwrap();}
 #[test]fn foreign_anchor(){let p=fixture("foreign");let(k,a)=keys();let c=genesis(&k,&a);assert!(open(&p,&k,&k,&c,0).is_err());std::fs::remove_file(p).unwrap();}
 #[test]fn stale_trust_limitation(){let p=fixture("stale");let(k,a)=keys();assert!(open(&p,&k,&a,&genesis(&k,&a),0).is_ok());std::fs::remove_file(p).unwrap();}
}
