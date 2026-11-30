//! G194 exclusive cooperative file ownership and signed journal candidate. .dlw
//! Requires a pre-existing journal and Rust >=1.89. Advisory locks only.
use std::{fs::{File,OpenOptions},io::{self,Read,Write,Seek,SeekFrom},path::Path};
type Digest=[u8;32];
type Signature=[u8;64];
const WIDTH:usize=129;
const LIMIT:usize=128;
fn bad()->io::Error{io::Error::new(io::ErrorKind::InvalidData,"journal admission denied")}
pub struct Journal{file:File,ledger:Digest,head:Digest,count:usize,pending:Option<Digest>,poisoned:bool}
fn message(ledger:Digest,index:usize,row:&[u8])->Vec<u8>{
 let mut m=b"QUARTZ/G194\0".to_vec();m.extend(ledger);m.extend((index as u64).to_be_bytes());m.extend(row);m
}
impl Journal{
 pub fn open(path:&Path,ledger:Digest,genesis:Digest,verify:impl Fn(&[u8],&Signature)->bool)->io::Result<Self>{
  if ledger==[0;32]||genesis==[0;32]{return Err(bad())}
  let mut file=OpenOptions::new().read(true).append(true).open(path)?;
  file.try_lock().map_err(io::Error::from)?;
  file.seek(SeekFrom::Start(0))?;
  let mut bytes=Vec::new();(&mut file).take((2*LIMIT*WIDTH+1) as u64).read_to_end(&mut bytes)?;
  if bytes.len()>2*LIMIT*WIDTH||bytes.len()%WIDTH!=0{return Err(bad())}
  let mut j=Self{file,ledger,head:genesis,count:0,pending:None,poisoned:false};
  for (i,r) in bytes.chunks_exact(WIDTH).enumerate(){
   let sig:Signature=r[65..].try_into().map_err(|_|bad())?;
   if !verify(&message(ledger,i,&r[..65]),&sig){return Err(bad())}
   let prev:Digest=r[1..33].try_into().map_err(|_|bad())?;
   let next:Digest=r[33..65].try_into().map_err(|_|bad())?;
   if prev!=j.head||next==prev||next==[0;32]{return Err(bad())}
   match(r[0],j.pending){
    (1,None) if j.count<LIMIT=>j.pending=Some(next),
    (2,Some(p)) if p==next=>{j.head=next;j.count+=1;j.pending=None;},
    _=>return Err(bad())
   }
  }
  Ok(j)
 }
 pub fn head(&self)->Digest{self.head}
 pub fn pending(&self)->Option<Digest>{self.pending}
 fn append(&mut self,kind:u8,next:Digest,sign:&impl Fn(&[u8])->Signature,verify:&impl Fn(&[u8],&Signature)->bool)->io::Result<()>{
  let mut row=[0;WIDTH];row[0]=kind;row[1..33].copy_from_slice(&self.head);row[33..65].copy_from_slice(&next);
  let msg=message(self.ledger,2*self.count+usize::from(kind==2),&row[..65]);
  let sig=sign(&msg);if !verify(&msg,&sig){return Err(bad())}row[65..].copy_from_slice(&sig);
  self.file.write_all(&row)?;self.file.sync_all()
 }
 pub fn commit(&mut self,expected:Digest,next:Digest,sign:impl Fn(&[u8])->Signature,verify:impl Fn(&[u8],&Signature)->bool)->io::Result<()>{
  if self.poisoned||self.pending.is_some()||expected!=self.head||next==expected||next==[0;32]||self.count>=LIMIT{return Err(bad())}
  self.poisoned=true;
  self.append(1,next,&sign,&verify)?;self.pending=Some(next);
  self.append(2,next,&sign,&verify)?;self.head=next;self.pending=None;self.count+=1;self.poisoned=false;Ok(())
 }
}
#[cfg(test)]
mod tests{
 use super::*;
 // Deliberately noncryptographic fixture; verifies plumbing, not authenticity.
 fn sign(m:&[u8])->Signature{let mut s=[0u8;64];for(i,b)in m.iter().enumerate(){s[i%64]=s[i%64].wrapping_add(*b)}s}
 fn verify(m:&[u8],s:&Signature)->bool{sign(m)==*s}
 fn path(n:&str)->std::path::PathBuf{let p=std::env::temp_dir().join(format!("g194-{}-{}",std::process::id(),n));File::create(&p).unwrap();p}
 #[test]fn exclusive(){let p=path("exclusive");let a=Journal::open(&p,[7;32],[1;32],verify).unwrap();assert!(Journal::open(&p,[7;32],[1;32],verify).is_err());drop(a);assert!(Journal::open(&p,[7;32],[1;32],verify).is_ok());std::fs::remove_file(p).unwrap();}
 #[test]fn reopen(){let p=path("reopen");let mut j=Journal::open(&p,[7;32],[1;32],verify).unwrap();j.commit([1;32],[2;32],sign,verify).unwrap();drop(j);let j=Journal::open(&p,[7;32],[1;32],verify).unwrap();assert_eq!(j.head(),[2;32]);drop(j);assert!(Journal::open(&p,[8;32],[1;32],verify).is_err());std::fs::remove_file(p).unwrap();}
 #[test]fn invalid_signature(){let p=path("invalid");let mut j=Journal::open(&p,[7;32],[1;32],verify).unwrap();assert!(j.commit([1;32],[2;32],|_|[0;64],|_,_|false).is_err());assert!(j.commit([1;32],[2;32],sign,verify).is_err());drop(j);std::fs::remove_file(p).unwrap();}
 #[test]fn pending_hold(){let p=path("pending");let mut j=Journal::open(&p,[7;32],[1;32],verify).unwrap();j.append(1,[2;32],&sign,&verify).unwrap();drop(j);let mut j=Journal::open(&p,[7;32],[1;32],verify).unwrap();assert_eq!(j.pending(),Some([2;32]));assert_eq!(j.head(),[1;32]);assert!(j.commit([1;32],[3;32],sign,verify).is_err());drop(j);std::fs::remove_file(p).unwrap();}
}
