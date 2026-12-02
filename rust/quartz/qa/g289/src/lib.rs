//! G289 instrumented incremental persistent admission, full-byte reconciliation. .dlw
use quartz_g284::{Trust,message,ROW,LIMIT,BUDGET};
use quartz_g282::{verify,BODY,RECEIPT};
use quartz_g286::Index;
use ed25519_dalek::Signature;
use sha2::{Digest,Sha256};
use std::{collections::BTreeSet,fs::{File,OpenOptions},io::{self,Read,Write,Seek,SeekFrom},path::{Path,PathBuf}};
use std::os::unix::fs::{MetadataExt,OpenOptionsExt};
type H=[u8;32];
fn h(b:&[u8])->H{Sha256::digest(b).into()}
fn bad()->io::Error{io::Error::new(io::ErrorKind::InvalidData,"incremental retention denied")}
fn scan(f:&mut File)->io::Result<Vec<u8>>{f.seek(SeekFrom::Start(0))?;let mut b=Vec::new();f.take((BUDGET+1)as u64).read_to_end(&mut b)?;if b.len()>BUDGET{return Err(bad())}Ok(b)}
fn id(f:&File)->io::Result<(u64,u64)>{let m=f.metadata()?;if !m.is_file(){return Err(bad())}Ok((m.dev(),m.ino()))}
fn attached(p:&Path,f:&File)->io::Result<bool>{let m=std::fs::symlink_metadata(p)?;Ok(m.is_file()&&(m.dev(),m.ino())==id(f)?)}
pub struct Store<'a>{file:File,path:PathBuf,source:File,source_path:PathBuf,t:&'a Trust,rows:Vec<u8>,seen:BTreeSet<H>,tip:H,poisoned:bool}
impl<'a> Store<'a>{
 pub fn open(path:&Path,source:&Path,t:&'a Trust,expected:&[[u8;BODY]],pin:H)->io::Result<Self>{
 if expected.len()>LIMIT{return Err(bad())}
 let mut f=OpenOptions::new().read(true).append(true).custom_flags(libc::O_NOFOLLOW|libc::O_NONBLOCK).open(path)?;
 let s=OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW|libc::O_NONBLOCK).open(source)?;
 if id(&f)?==id(&s)?{return Err(bad())}s.try_lock_shared().map_err(io::Error::from)?;f.try_lock().map_err(io::Error::from)?;
 let rows=scan(&mut f)?;let index=Index::restore(t,&rows,expected,pin).ok_or_else(bad)?;
 if index.count()!=expected.len()||scan(&mut f)?!=rows||!attached(path,&f)?||!attached(source,&s)?{return Err(bad())}
 let seen=expected.iter().map(|b|b[224..256].try_into().unwrap()).collect();
 Ok(Self{file:f,path:path.into(),source:s,source_path:source.into(),t,rows,seen,tip:pin,poisoned:false})
 }
 pub fn state(&self)->Option<(usize,H)>{if self.poisoned{None}else{Some((self.rows.len()/ROW,self.tip))}}
 pub fn retain(&mut self,r:&[u8;ROW],b:&[u8;BODY],prior:H)->io::Result<H>{self.retain_inner(r,b,prior,false)}
 fn retain_inner(&mut self,r:&[u8;ROW],b:&[u8;BODY],prior:H,interrupt:bool)->io::Result<H>{
 let n=self.rows.len()/ROW;let ch:H=b[224..256].try_into().unwrap();
 if self.poisoned||n>=LIMIT||prior!=self.tip||r[..8]!=(n as u64).to_be_bytes()||r[8..40]!=self.tip||b[..32]!=self.t.constitution||b[32..64]!=self.t.source_ledger||self.seen.contains(&ch)||!verify(&self.t.observer,&r[40..40+RECEIPT],b)||!Signature::from_slice(&r[40+RECEIPT..]).is_ok_and(|s|self.t.writer.verify_strict(&message(self.t,&r[..40+RECEIPT]),&s).is_ok()){return Err(bad())}
 self.poisoned=true;
 if !attached(&self.path,&self.file)?||!attached(&self.source_path,&self.source)?||scan(&mut self.file)?!=self.rows{return Err(bad())}
 #[cfg(test)] if interrupt{self.file.write_all(&r[..100])?;self.file.sync_all()?;return Err(bad())}
 let _=interrupt;
 #[cfg(test)] hook(0);
 self.file.write_all(&r[..100])?;
 #[cfg(test)] hook(1);
 self.file.write_all(&r[100..])?;
 #[cfg(test)] hook(2);
 self.file.sync_all()?;
 #[cfg(test)] hook(3);
 let actual=scan(&mut self.file)?;
 if actual.len()!=self.rows.len()+ROW||!actual.starts_with(&self.rows)||&actual[self.rows.len()..]!=r||!attached(&self.path,&self.file)?||!attached(&self.source_path,&self.source)?{return Err(bad())}
 #[cfg(test)] hook(4);
 self.rows=actual;self.seen.insert(ch);self.tip=h(r);self.poisoned=false;Ok(self.tip)
 }
}
#[cfg(test)]
mod tests{
 use super::*;use ed25519_dalek::{SigningKey,Signer};
 #[test]fn persistent_incremental(){
 let o=SigningKey::from_bytes(&[1;32]);let w=SigningKey::from_bytes(&[2;32]);
 let t=Trust{constitution:[3;32],source_ledger:[4;32],retention_ledger:[5;32],observer:o.verifying_key(),writer:w.verifying_key()};
 let make=|i:usize,prior:H,challenge:usize|->([u8;ROW],[u8;BODY]){
 let mut b=[1;BODY];b[..32].copy_from_slice(&t.constitution);b[32..64].copy_from_slice(&t.source_ledger);b[224..232].copy_from_slice(&(challenge as u64+1).to_be_bytes());b[256..264].copy_from_slice(&376u64.to_be_bytes());b[264..272].copy_from_slice(&376u64.to_be_bytes());b[272..280].fill(0);b[280]=0;
 let mut m=b"QUARTZ/G282/CHECKPOINT-INTERRUPTION\0".to_vec();m.extend(b);let mut r=(i as u64).to_be_bytes().to_vec();r.extend(prior);r.extend(b);r.extend(o.sign(&m).to_bytes());r.extend(w.sign(&message(&t,&r)).to_bytes());(r.try_into().unwrap(),b)
 };
 let d=std::env::temp_dir().join(format!("g289-{}",std::process::id()));std::fs::create_dir(&d).unwrap();let p=d.join("ledger");let s=d.join("source");std::fs::write(&p,[]).unwrap();std::fs::write(&s,b"sealed").unwrap();
 let mut store=Store::open(&p,&s,&t,&[],[0;32]).unwrap();let mut expected=Vec::new();let mut tip=[0;32];
 for i in 0..128{let(r,b)=make(i,tip,i);tip=store.retain(&r,&b,tip).unwrap();expected.push(b);assert_eq!(store.state(),Some((i+1,tip)));}
 let(r,b)=make(128,tip,0);assert!(store.retain(&r,&b,tip).is_err());assert_eq!(store.state(),Some((128,tip)));drop(store);
 let frozen=std::fs::read(&p).unwrap();assert_eq!(frozen.len(),128*ROW);assert_eq!(quartz_g284::replay(&t,&frozen,&expected),Some(tip));
 assert!(Store::open(&p,&s,&t,&[],[0;32]).is_err());let mut store=Store::open(&p,&s,&t,&expected,tip).unwrap();
 let(r,b)=make(128,tip,128);assert!(store.retain_inner(&r,&b,tip,true).is_err());assert!(store.state().is_none());assert!(store.retain(&r,&b,tip).is_err());drop(store);
 let mut fractured=frozen;fractured.extend(&r[..100]);assert_eq!(std::fs::read(&p).unwrap(),fractured);assert!(Store::open(&p,&s,&t,&expected,tip).is_err());assert_eq!(std::fs::read(&s).unwrap(),b"sealed");std::fs::remove_dir_all(d).unwrap();
 }
}

#[cfg(test)]
fn hook(stage:u8){
 if std::env::var("G289_STAGE").ok().and_then(|s|s.parse::<u8>().ok())!=Some(stage){return}
 let p=std::env::var_os("G289_READY").unwrap();
 let mut f=OpenOptions::new().write(true).create_new(true).open(p).unwrap();
 f.write_all(&[stage]).unwrap();f.sync_all().unwrap();
 loop{std::thread::park();}
}
#[cfg(test)]
mod process_tests{
 use super::*;use ed25519_dalek::{SigningKey,Signer};use std::os::unix::process::ExitStatusExt;
 fn fixture()->(Trust,[u8;ROW],[u8;BODY],[u8;ROW],[u8;BODY]){
 let o=SigningKey::from_bytes(&[1;32]);let w=SigningKey::from_bytes(&[2;32]);
 let t=Trust{constitution:[3;32],source_ledger:[4;32],retention_ledger:[5;32],observer:o.verifying_key(),writer:w.verifying_key()};
 let make=|i:u64,prior:H|->([u8;ROW],[u8;BODY]){
 let mut b=[1;BODY];b[..32].copy_from_slice(&t.constitution);b[32..64].copy_from_slice(&t.source_ledger);b[224..232].copy_from_slice(&(i+1).to_be_bytes());b[256..264].copy_from_slice(&376u64.to_be_bytes());b[264..272].copy_from_slice(&376u64.to_be_bytes());b[272..280].fill(0);b[280]=0;
 let mut m=b"QUARTZ/G282/CHECKPOINT-INTERRUPTION\0".to_vec();m.extend(b);let mut r=i.to_be_bytes().to_vec();r.extend(prior);r.extend(b);r.extend(o.sign(&m).to_bytes());r.extend(w.sign(&message(&t,&r)).to_bytes());(r.try_into().unwrap(),b)
 };
 let(a,b)=make(0,[0;32]);let(c,d)=make(1,h(&a));(t,a,b,c,d)
 }
 #[test]fn child_writer(){
 let Some(d)=std::env::var_os("G289_DIR")else{return};let d=PathBuf::from(d);
 let(t,a,b,c,e)=fixture();let mut store=Store::open(&d.join("ledger"),&d.join("source"),&t,&[b],h(&a)).unwrap();
 store.retain(&c,&e,h(&a)).unwrap();panic!("expected hook");
 }
 #[test]fn five_process_interruptions(){
 let(t,a,b,c,e)=fixture();let base=std::env::temp_dir().join(format!("g289-kill-{}",std::process::id()));std::fs::create_dir(&base).unwrap();
 for(stage,cut)in [0usize,100,ROW,ROW,ROW].into_iter().enumerate(){
 let d=base.join(stage.to_string());std::fs::create_dir(&d).unwrap();let p=d.join("ledger");let s=d.join("source");let ready=d.join("ready");std::fs::write(&p,a).unwrap();std::fs::write(&s,b"sealed").unwrap();
 let mut child=std::process::Command::new(std::env::current_exe().unwrap()).args(["--exact","process_tests::child_writer","--nocapture"]).env("G289_DIR",&d).env("G289_READY",&ready).env("G289_STAGE",stage.to_string()).spawn().unwrap();
 let deadline=std::time::Instant::now()+std::time::Duration::from_secs(30);
 loop{if std::fs::read(&ready).ok().as_deref()==Some(&[stage as u8]){break}if let Some(status)=child.try_wait().unwrap(){panic!("child exited {status}")}if std::time::Instant::now()>=deadline{let _=child.kill();let _=child.wait();panic!("hook timeout")}std::thread::sleep(std::time::Duration::from_millis(10));}
 child.kill().unwrap();assert_eq!(child.wait().unwrap().signal(),Some(9));
 let mut observed=a.to_vec();observed.extend(&c[..cut]);assert_eq!(std::fs::read(&p).unwrap(),observed);
 assert_eq!(std::fs::read(&s).unwrap(),b"sealed");
 if cut==0{drop(Store::open(&p,&s,&t,&[b],h(&a)).unwrap())}else{assert!(Store::open(&p,&s,&t,&[b],h(&a)).is_err())}
 if cut==ROW{drop(Store::open(&p,&s,&t,&[b,e],h(&c)).unwrap())}else{assert!(Store::open(&p,&s,&t,&[b,e],h(&c)).is_err())}
 assert_eq!(std::fs::read(&p).unwrap(),observed);println!("G289 SIGKILL stage={stage} suffix={cut} exact readback");
 }
 std::fs::remove_dir_all(base).unwrap();
 }
}
