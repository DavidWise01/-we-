//! G198 persistent witness ancestry candidate. .dlw
//! Cooperative file ownership; external rollback and physical durability unqualified.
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
pub struct Store{file:File,keys:[VerifyingKey;3],ledger:Hash,genesis:Hash,journal_key:VerifyingKey,rows:Vec<Evidence>,poisoned:bool}
impl Store{
 pub fn open(path:&Path,keys:[VerifyingKey;3],ledger:Hash,genesis:Hash,journal_key:VerifyingKey)->io::Result<Self>{
  if ledger==[0;32]||genesis==[0;32]||journal_key.is_weak()||keys.iter().any(|k|k.is_weak()||*k==journal_key)||keys[0]==keys[1]||keys[0]==keys[2]||keys[1]==keys[2]{return Err(bad())}
  let mut file=OpenOptions::new().read(true).append(true).open(path)?;file.try_lock().map_err(io::Error::from)?;file.seek(SeekFrom::Start(0))?;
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
 pub fn qualifies(&self,journal:&[u8],minimum:u16)->bool{
  !self.poisoned&&self.rows.len()<LIMIT&&!self.contradiction()&&journal.len()%WIDTH==0&&journal.len()/WIDTH>=minimum as usize&&(0..3).all(|i|self.rows.iter().any(|e|e.witness==i&&e.journal==journal))
 }
}
#[cfg(test)]
mod tests{
 use super::*;use ed25519_dalek::{SigningKey,Signer};
 fn keys()->[SigningKey;4]{[1,2,3,4].map(|n|SigningKey::from_bytes(&[n;32]))}
 fn path(n:&str)->std::path::PathBuf{let p=std::env::temp_dir().join(format!("g198-{}-{}",std::process::id(),n));File::create(&p).unwrap();p}
 fn open(p:&Path,k:&[SigningKey;4])->io::Result<Store>{Store::open(p,[k[0].verifying_key(),k[1].verifying_key(),k[2].verifying_key()],[7;32],[8;32],k[3].verifying_key())}
 fn journal(k:&SigningKey,next:u8)->Vec<u8>{let mut r=vec![1];r.extend([8;32]);r.extend([next;32]);let mut m=b"QUARTZ/G195\0".to_vec();m.extend([7;32]);m.extend(0u64.to_be_bytes());m.extend(&r);r.extend(k.sign(&m).to_bytes());r}
 fn receipt(k:&[SigningKey;4],i:u8,j:Vec<u8>)->Evidence{let signature=k[i as usize].sign(&message([7;32],[8;32],&k[3].verifying_key(),&j)).to_bytes();Evidence{witness:i,journal:j,signature}}
 #[test]fn replay(){let p=path("replay");let k=keys();let j=journal(&k[3],9);let mut s=open(&p,&k).unwrap();for i in 0..3{s.observe(receipt(&k,i,j.clone())).unwrap()}assert!(s.qualifies(&j,1));drop(s);let s=open(&p,&k).unwrap();assert!(s.qualifies(&j,1));assert_eq!(s.retained(),3);drop(s);std::fs::remove_file(p).unwrap();}
 #[test]fn contradiction(){let p=path("fork");let k=keys();let a=journal(&k[3],9);let b=journal(&k[3],10);let mut s=open(&p,&k).unwrap();s.observe(receipt(&k,0,a)).unwrap();s.observe(receipt(&k,1,b)).unwrap();assert!(s.contradiction());drop(s);assert!(open(&p,&k).unwrap().contradiction());std::fs::remove_file(p).unwrap();}
 #[test]fn prefix_relation(){assert_eq!(relation(b"a",b"ab"),Relation::Extension);assert_eq!(relation(b"a",b"bc"),Relation::Contradiction);}
 #[test]fn torn_frame(){let p=path("torn");let k=keys();OpenOptions::new().append(true).open(&p).unwrap().write_all(&[0]).unwrap();assert!(open(&p,&k).is_err());std::fs::remove_file(p).unwrap();}
 #[test]fn invalid_journal(){let p=path("invalid");let k=keys();let mut s=open(&p,&k).unwrap();assert!(s.observe(receipt(&k,0,vec![0;129])).is_err());assert_eq!(s.retained(),0);drop(s);std::fs::remove_file(p).unwrap();}
}
