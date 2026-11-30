//! G195 pinned Ed25519 journal; new format, no implicit migration. .dlw
use ed25519_dalek::{Signature as EdSignature, VerifyingKey};
use std::{fs::{File,OpenOptions},io::{self,Read,Write,Seek,SeekFrom},path::Path};
type Digest=[u8;32];
type Signature=[u8;64];
const WIDTH:usize=129;
const LIMIT:usize=128;
fn bad()->io::Error{io::Error::new(io::ErrorKind::InvalidData,"journal admission denied")}
pub struct Journal{file:File,ledger:Digest,head:Digest,count:usize,pending:Option<Digest>,poisoned:bool,key:VerifyingKey}
fn message(ledger:Digest,index:usize,row:&[u8])->Vec<u8>{
 let mut m=b"QUARTZ/G195\0".to_vec();m.extend(ledger);m.extend((index as u64).to_be_bytes());m.extend(row);m
}
impl Journal{
 pub fn open(path:&Path,ledger:Digest,genesis:Digest,key:VerifyingKey)->io::Result<Self>{
  if ledger==[0;32]||genesis==[0;32]{return Err(bad())}
  let mut file=OpenOptions::new().read(true).append(true).open(path)?;
  file.try_lock().map_err(io::Error::from)?;
  file.seek(SeekFrom::Start(0))?;
  let mut bytes=Vec::new();(&mut file).take((2*LIMIT*WIDTH+1) as u64).read_to_end(&mut bytes)?;
  if bytes.len()>2*LIMIT*WIDTH||bytes.len()%WIDTH!=0{return Err(bad())}
  let mut j=Self{file,ledger,head:genesis,count:0,pending:None,poisoned:false,key};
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
}

#[cfg(test)]
mod tests {
 use super::*;
 use ed25519_dalek::{SigningKey,Signer};
 fn key()->SigningKey{SigningKey::from_bytes(&[42;32])}
 fn path(n:&str)->std::path::PathBuf{let p=std::env::temp_dir().join(format!("g195-{}-{}",std::process::id(),n));File::create(&p).unwrap();p}
 #[test]fn pinned_key(){let p=path("key");let k=key();let mut j=Journal::open(&p,[7;32],[1;32],k.verifying_key()).unwrap();j.commit([1;32],[2;32],|m|k.sign(m).to_bytes()).unwrap();drop(j);assert!(Journal::open(&p,[7;32],[1;32],SigningKey::from_bytes(&[43;32]).verifying_key()).is_err());assert_eq!(Journal::open(&p,[7;32],[1;32],k.verifying_key()).unwrap().head(),[2;32]);std::fs::remove_file(p).unwrap();}
 #[test]fn abort_retains_head(){let p=path("abort");let k=key();let mut j=Journal::open(&p,[7;32],[1;32],k.verifying_key()).unwrap();j.append(1,[2;32],&|m|k.sign(m).to_bytes()).unwrap();drop(j);let mut j=Journal::open(&p,[7;32],[1;32],k.verifying_key()).unwrap();j.abort_pending([1;32],[2;32],|m|k.sign(m).to_bytes()).unwrap();drop(j);let j=Journal::open(&p,[7;32],[1;32],k.verifying_key()).unwrap();assert_eq!(j.head(),[1;32]);assert_eq!(j.pending(),None);assert_eq!(j.count,1);drop(j);assert_eq!(std::fs::metadata(&p).unwrap().len(),258);std::fs::remove_file(p).unwrap();}
 #[test]fn wrong_signer(){let p=path("wrong");let k=key();let mut j=Journal::open(&p,[7;32],[1;32],k.verifying_key()).unwrap();assert!(j.commit([1;32],[2;32],|m|SigningKey::from_bytes(&[43;32]).sign(m).to_bytes()).is_err());drop(j);assert_eq!(std::fs::metadata(&p).unwrap().len(),0);std::fs::remove_file(p).unwrap();}
}
