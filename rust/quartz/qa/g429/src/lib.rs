//! G429 twenty-first-family append-only retention. .dlw
use quartz_g427::{verify,BODY,RECEIPT};
use ed25519_dalek::{Signature,VerifyingKey};
use sha2::{Digest,Sha256};
use std::{collections::BTreeSet,fs::{File,OpenOptions},io::{self,Read,Write,Seek,SeekFrom},path::{Path,PathBuf}};
use std::os::unix::fs::{MetadataExt,OpenOptionsExt};
type H=[u8;32];
pub const ROW:usize=8+32+RECEIPT+64;
pub const LIMIT:usize=8192;
pub const BUDGET:usize=ROW*LIMIT;
fn h(b:&[u8])->H{Sha256::digest(b).into()}
fn bad()->io::Error{io::Error::new(io::ErrorKind::InvalidData,"twenty-first-family retention denied")}
pub struct Trust{pub constitution:H,pub source_ledger:H,pub retention_ledger:H,pub observer:VerifyingKey,pub writer:VerifyingKey}
impl Trust{fn valid(&self)->bool{self.constitution!=[0;32]&&self.source_ledger!=[0;32]&&self.retention_ledger!=[0;32]&&self.source_ledger!=self.retention_ledger&&self.observer!=self.writer&&!self.observer.is_weak()&&!self.writer.is_weak()}}
pub fn message(t:&Trust,b:&[u8])->Vec<u8>{let mut m=b"QUARTZ/G429/ROW\0".to_vec();m.extend(t.constitution);m.extend(t.retention_ledger);m.extend(b);m}
pub fn replay(t:&Trust,rows:&[u8],expected:&[[u8;BODY]])->Option<H>{
 if !t.valid()||rows.len()%ROW!=0||rows.len()>BUDGET||rows.len()/ROW!=expected.len(){return None}
 let mut tip=[0;32];let mut seen=BTreeSet::new();
 for(i,r)in rows.chunks_exact(ROW).enumerate(){
 let b=&expected[i];
 if r[..8]!=(i as u64).to_be_bytes()||r[8..40]!=tip||b[..32]!=t.constitution||b[32..64]!=t.source_ledger||!seen.insert(&b[192..224])||!verify(&t.observer,&r[40..40+RECEIPT],b)||!Signature::from_slice(&r[40+RECEIPT..]).is_ok_and(|s|t.writer.verify_strict(&message(t,&r[..40+RECEIPT]),&s).is_ok()){return None}
 tip=h(r);
 }Some(tip)
}
fn scan(f:&mut File)->io::Result<Vec<u8>>{f.seek(SeekFrom::Start(0))?;let mut b=Vec::new();f.take((BUDGET+1)as u64).read_to_end(&mut b)?;if b.len()>BUDGET{return Err(bad())}Ok(b)}
fn id(f:&File)->io::Result<(u64,u64)>{let m=f.metadata()?;if !m.is_file(){return Err(bad())}Ok((m.dev(),m.ino()))}
fn attached(p:&Path,f:&File)->io::Result<bool>{let m=std::fs::symlink_metadata(p)?;Ok(m.is_file()&&(m.dev(),m.ino())==id(f)?)}
pub struct Store<'a>{file:File,path:PathBuf,source:File,source_path:PathBuf,t:&'a Trust,rows:Vec<u8>,expected:Vec<[u8;BODY]>,poisoned:bool}
impl<'a> Store<'a>{
 pub fn open(path:&Path,source:&Path,t:&'a Trust,expected:&[[u8;BODY]],pin:H)->io::Result<Self>{
 if expected.len()>LIMIT{return Err(bad())}
 let mut f=OpenOptions::new().read(true).append(true).custom_flags(libc::O_NOFOLLOW|libc::O_NONBLOCK).open(path)?;
 let s=OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW|libc::O_NONBLOCK).open(source)?;
 if id(&f)?==id(&s)?{return Err(bad())}
 s.try_lock_shared().map_err(io::Error::from)?;f.try_lock().map_err(io::Error::from)?;
 let rows=scan(&mut f)?;
 if replay(t,&rows,expected)!=Some(pin)||scan(&mut f)?!=rows||!attached(path,&f)?||!attached(source,&s)?{return Err(bad())}
 Ok(Self{file:f,path:path.into(),source:s,source_path:source.into(),t,rows,expected:expected.to_vec(),poisoned:false})
 }
 pub fn retain(&mut self,row:&[u8;ROW],expected:[u8;BODY],prior:H)->io::Result<H>{
 if self.poisoned||self.expected.len()>=LIMIT||self.rows.chunks_exact(ROW).last().map(h).unwrap_or([0;32])!=prior{return Err(bad())}
 self.poisoned=true;
 if !attached(&self.path,&self.file)?||!attached(&self.source_path,&self.source)?||scan(&mut self.file)?!=self.rows{return Err(bad())}
 self.poisoned=false;
 let mut next=self.rows.clone();next.extend(row);let mut bodies=self.expected.clone();bodies.push(expected);
 let tip=replay(self.t,&next,&bodies).ok_or_else(bad)?;
 self.poisoned=true;self.file.write_all(row)?;self.file.sync_all()?;
 if scan(&mut self.file)?!=next||!attached(&self.path,&self.file)?||!attached(&self.source_path,&self.source)?{return Err(bad())}
 self.rows=next;self.expected=bodies;self.poisoned=false;Ok(tip)
 }
}
#[cfg(test)]
mod tests{
use super::*;use ed25519_dalek::{SigningKey,Signer};
#[test]fn persistent_replay(){
 let o=SigningKey::from_bytes(&[1;32]);let w=SigningKey::from_bytes(&[2;32]);
 let t=Trust{constitution:[3;32],source_ledger:[4;32],retention_ledger:[5;32],observer:o.verifying_key(),writer:w.verifying_key()};
 let mut b=[1;BODY];b[..32].copy_from_slice(&t.constitution);b[32..64].copy_from_slice(&t.source_ledger);b[224..232].copy_from_slice(&417u64.to_be_bytes());b[232..240].copy_from_slice(&417u64.to_be_bytes());b[240..248].fill(0);b[248]=0;
 let mut m=b"QUARTZ/G427/RETENTION-INTERRUPTION\0".to_vec();m.extend(b);let mut receipt=b.to_vec();receipt.extend(o.sign(&m).to_bytes());
 let make=|i:u64,tip:H|{let mut r=i.to_be_bytes().to_vec();r.extend(tip);r.extend(&receipt);r.extend(w.sign(&message(&t,&r)).to_bytes());let out:[u8;ROW]=r.try_into().unwrap();out};
 let d=std::env::temp_dir().join(format!("quartz-g429-{}",std::process::id()));std::fs::create_dir(&d).unwrap();
 let p=d.join("retention");let s=d.join("source");let a=d.join("alias");std::fs::write(&p,[]).unwrap();std::fs::write(&s,b"sealed").unwrap();std::fs::hard_link(&s,&a).unwrap();
 assert!(Store::open(&a,&s,&t,&[],[0;32]).is_err());
 let mut g=Store::open(&p,&s,&t,&[],[0;32]).unwrap();assert!(Store::open(&p,&s,&t,&[],[0;32]).is_err());
 let r=make(0,[0;32]);let tip=g.retain(&r,b,[0;32]).unwrap();assert_eq!(tip,h(&r));
 assert!(g.retain(&make(1,tip),b,tip).is_err());assert!(g.retain(&r,b,[0;32]).is_err());drop(g);
 drop(Store::open(&p,&s,&t,&[b],tip).unwrap());assert!(Store::open(&p,&s,&t,&[],[0;32]).is_err());
 for cut in 1..ROW{assert!(replay(&t,&r[..cut],&[b]).is_none())}
 OpenOptions::new().append(true).open(&p).unwrap().write_all(&[0]).unwrap();assert!(Store::open(&p,&s,&t,&[b],tip).is_err());assert_eq!(std::fs::metadata(&p).unwrap().len(),418);assert_eq!(std::fs::read(&s).unwrap(),b"sealed");
 std::fs::remove_dir_all(d).unwrap();
}
}
