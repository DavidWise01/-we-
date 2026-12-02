//! G271 cooperative filesystem retention candidate. .dlw
use quartz_g270::{Context, replay, ROW, LIMIT};
use std::{fs::{File,OpenOptions},io::{self,Read,Write,Seek,SeekFrom},path::Path};
use std::os::unix::fs::{MetadataExt,OpenOptionsExt};
const BUDGET:usize=ROW*LIMIT;
fn denied()->io::Error{io::Error::new(io::ErrorKind::InvalidData,"retention denied")}
fn same(a:&File,b:&File)->io::Result<bool>{let a=a.metadata()?;let b=b.metadata()?;Ok(a.dev()==b.dev()&&a.ino()==b.ino())}
fn scan(f:&mut File)->io::Result<Vec<u8>>{
 f.seek(SeekFrom::Start(0))?;let mut b=Vec::new();f.take((BUDGET+1)as u64).read_to_end(&mut b)?;
 if b.len()>BUDGET{return Err(denied())}Ok(b)
}
pub struct Retention<'a>{file:File,source:File,ctx:&'a Context,rows:Vec<u8>,expected:Vec<[u8;217]>,poisoned:bool}
impl<'a> Retention<'a>{
 /// Existing files only. External expected observations remain caller supplied.
 pub fn open(path:&Path,source:&Path,ctx:&'a Context,expected:&[[u8;217]],pin:[u8;32])->io::Result<Self>{
 if expected.len()>LIMIT{return Err(denied())}
 let src=OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW|libc::O_NONBLOCK).open(source)?;
 let mut file=OpenOptions::new().read(true).append(true).custom_flags(libc::O_NOFOLLOW|libc::O_NONBLOCK).open(path)?;
 if !src.metadata()?.is_file()||!file.metadata()?.is_file()||same(&src,&file)?{return Err(denied())}
 src.try_lock_shared().map_err(io::Error::from)?;file.try_lock().map_err(io::Error::from)?;
 let rows=scan(&mut file)?;if replay(ctx,&rows,expected)!=Some(pin)||scan(&mut file)?!=rows{return Err(denied())}
 Ok(Self{file,source:src,ctx,rows,expected:expected.to_vec(),poisoned:false})
 }
 pub fn retain(&mut self,row:&[u8;ROW],expected:[u8;217])->io::Result<[u8;32]>{
 if self.poisoned||self.expected.len()>=LIMIT||same(&self.source,&self.file)?{return Err(denied())}
 if scan(&mut self.file)?!=self.rows{self.poisoned=true;return Err(denied())}
 let mut next=self.rows.clone();next.extend(row);let mut bodies=self.expected.clone();bodies.push(expected);
 let head=replay(self.ctx,&next,&bodies).ok_or_else(denied)?;
 self.poisoned=true;self.file.write_all(row)?;self.file.sync_all()?;
 if scan(&mut self.file)?!=next{return Err(denied())}
 self.rows=next;self.expected=bodies;self.poisoned=false;Ok(head)
 }
}
#[cfg(test)]
mod tests{
 use super::*;use ed25519_dalek::{SigningKey,Signer};use sha2::{Digest,Sha256};
 #[test]fn persistence_alias_and_fracture(){
 let d=std::env::temp_dir().join(format!("quartz-g271-{}",std::process::id()));std::fs::create_dir(&d).unwrap();
 let p=d.join("retention");let s=d.join("source");let a=d.join("alias");std::fs::write(&p,[]).unwrap();std::fs::write(&s,b"sealed").unwrap();std::fs::hard_link(&s,&a).unwrap();
 let k=[1,2,3,4,5].map(|n|SigningKey::from_bytes(&[n;32]));
 let c=Context{constitution:[6;32],ledger:[7;32],observer:k[0].verifying_key(),writer:k[1].verifying_key(),witnesses:[k[2].verifying_key(),k[3].verifying_key(),k[4].verifying_key()]};
 assert!(Retention::open(&a,&s,&c,&[],[0;32]).is_err());
 let mut e=[1;217];e[..32].copy_from_slice(&c.constitution);e[192..216].fill(0);e[216]=0;
 let mut m=b"QUARTZ/G267/IDENTIFIED-INTERRUPTION\0".to_vec();m.extend(e);
 let mut r=vec![0;40];r.extend(e);r.extend(k[0].sign(&m).to_bytes());
 let mut m=b"QUARTZ/G268/ROW\0".to_vec();m.extend(c.constitution);m.extend(c.ledger);m.extend(&r);r.extend(k[1].sign(&m).to_bytes());
 let row:[u8;ROW]=r.try_into().unwrap();let mut g=Retention::open(&p,&s,&c,&[],[0;32]).unwrap();
 assert!(Retention::open(&p,&s,&c,&[],[0;32]).is_err());
 let head=g.retain(&row,e).unwrap();assert_eq!(head,<[u8;32]>::from(Sha256::digest(row)));assert!(g.retain(&row,e).is_err());drop(g);
 assert!(Retention::open(&p,&s,&c,&[],[0;32]).is_err());
 drop(Retention::open(&p,&s,&c,&[e],head).unwrap());
 OpenOptions::new().append(true).open(&p).unwrap().write_all(&[0]).unwrap();
 assert!(Retention::open(&p,&s,&c,&[e],head).is_err());
 assert_eq!(std::fs::read(&s).unwrap(),b"sealed");assert_eq!(std::fs::metadata(&p).unwrap().len(),386);
 std::fs::remove_dir_all(d).unwrap();
 }
}
