//! G281 cooperative checkpoint retention with test-only interruption hooks. .dlw
use quartz_g270::{Context,CHECKPOINT,ROW,LIMIT};
use quartz_g277::{succession,CHECKPOINT_BUDGET};
use sha2::{Digest,Sha256};
use std::{fs::{File,OpenOptions},io::{self,Read,Write,Seek,SeekFrom},path::{Path,PathBuf}};
use std::os::unix::fs::{MetadataExt,OpenOptionsExt};
type H=[u8;32];
fn h(b:&[u8])->H{Sha256::digest(b).into()}
fn bad()->io::Error{io::Error::new(io::ErrorKind::InvalidData,"checkpoint retention denied")}
fn scan(f:&mut File,cap:usize)->io::Result<Vec<u8>>{f.seek(SeekFrom::Start(0))?;let mut b=Vec::new();f.take((cap+1)as u64).read_to_end(&mut b)?;if b.len()>cap{return Err(bad())}Ok(b)}
fn id(f:&File)->io::Result<(u64,u64)>{let m=f.metadata()?;if !m.is_file(){return Err(bad())}Ok((m.dev(),m.ino()))}
fn attached(p:&Path,f:&File)->io::Result<bool>{let m=std::fs::symlink_metadata(p)?;Ok(m.is_file()&&(m.dev(),m.ino())==id(f)?)}
pub struct Store<'a>{cp:File,rows:File,cp_path:PathBuf,row_path:PathBuf,c:&'a Context,history:Vec<u8>,poisoned:bool}
impl<'a> Store<'a>{
 /// Existing signed genesis required. Observed rows must match the anchored prefix.
 pub fn open(cp:&Path,rows:&Path,c:&'a Context,pin:H,expected:&[[u8;217]])->io::Result<Self>{
 if expected.len()>LIMIT{return Err(bad())}
 let mut a=OpenOptions::new().read(true).append(true).custom_flags(libc::O_NOFOLLOW|libc::O_NONBLOCK).open(cp)?;
 let mut b=OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW|libc::O_NONBLOCK).open(rows)?;
 if id(&a)?==id(&b)?{return Err(bad())}
 b.try_lock_shared().map_err(io::Error::from)?;a.try_lock().map_err(io::Error::from)?;
 let history=scan(&mut a,CHECKPOINT_BUDGET)?;let raw=scan(&mut b,ROW*LIMIT)?;
 if succession(c,&history,pin,&raw,expected)!=Some(pin)||scan(&mut a,CHECKPOINT_BUDGET)?!=history||scan(&mut b,ROW*LIMIT)?!=raw||!attached(cp,&a)?||!attached(rows,&b)?{return Err(bad())}
 // Release row lock to allow the separate row writer to advance.
 b.unlock()?;
 Ok(Self{cp:a,rows:b,cp_path:cp.into(),row_path:rows.into(),c,history,poisoned:false})
 }
 pub fn append(&mut self,record:&[u8;CHECKPOINT],expected:&[[u8;217]],prior_pin:H)->io::Result<H>{
 if self.poisoned||expected.len()>LIMIT||self.history.len()+CHECKPOINT>CHECKPOINT_BUDGET||h(&self.history[self.history.len()-CHECKPOINT..])!=prior_pin{return Err(bad())}
 self.rows.try_lock_shared().map_err(io::Error::from)?;
 let result=self.append_locked(record,expected);
 if let Err(e)=self.rows.unlock(){self.poisoned=true;return Err(e)}
 result
 }
 fn append_locked(&mut self,record:&[u8;CHECKPOINT],expected:&[[u8;217]])->io::Result<H>{
 if !attached(&self.cp_path,&self.cp)?||!attached(&self.row_path,&self.rows)?||scan(&mut self.cp,CHECKPOINT_BUDGET)?!=self.history{self.poisoned=true;return Err(bad())}
 let raw=scan(&mut self.rows,ROW*LIMIT)?;
 let mut next=self.history.clone();next.extend(record);let pin=h(record);
 if succession(self.c,&next,pin,&raw,expected)!=Some(pin){return Err(bad())}
 self.poisoned=true;
 #[cfg(test)] interruption(0);
 self.cp.write_all(&record[..92])?;
 #[cfg(test)] interruption(1);
 self.cp.write_all(&record[92..216])?;
 #[cfg(test)] interruption(2);
 self.cp.write_all(&record[216..])?;
 #[cfg(test)] interruption(3);
 self.cp.sync_all()?;
 #[cfg(test)] interruption(4);
 if scan(&mut self.cp,CHECKPOINT_BUDGET)?!=next||scan(&mut self.rows,ROW*LIMIT)?!=raw||!attached(&self.cp_path,&self.cp)?||!attached(&self.row_path,&self.rows)?{return Err(bad())}
 #[cfg(test)] interruption(5);
 self.history=next;self.poisoned=false;Ok(pin)
 }
}
#[cfg(test)]
fn interruption(stage:u8){
 if std::env::var("QUARTZ_G281_STAGE").ok().and_then(|x|x.parse::<u8>().ok())!=Some(stage){return}
 let path=std::env::var_os("QUARTZ_G281_READY").expect("ready path");
 let mut f=OpenOptions::new().write(true).create_new(true).open(path).unwrap();
 f.write_all(&[stage]).unwrap();f.sync_all().unwrap();
 loop{std::thread::park();}
}
#[cfg(test)]
mod tests{
 use super::*;use ed25519_dalek::{SigningKey,Signer};
 #[test]fn restart_and_fracture(){
 let k=[1,2,3,4,5].map(|n|SigningKey::from_bytes(&[n;32]));
 let c=Context{constitution:[6;32],ledger:[7;32],observer:k[0].verifying_key(),writer:k[1].verifying_key(),witnesses:[k[2].verifying_key(),k[3].verifying_key(),k[4].verifying_key()]};
 let cp=|epoch:u64,prev:H,rows:&[u8]|{
 let mut b=vec![0;184];b[..32].copy_from_slice(&c.constitution);b[32..64].copy_from_slice(&c.ledger);b[64..72].copy_from_slice(&((rows.len()/ROW)as u64).to_be_bytes());b[72..80].copy_from_slice(&(rows.len()as u64).to_be_bytes());if !rows.is_empty(){b[80..112].copy_from_slice(&h(&rows[rows.len()-ROW..]))}b[112..144].copy_from_slice(&prev);b[144..152].copy_from_slice(&epoch.to_be_bytes());b[152]=(epoch+1)as u8;let mut m=b"QUARTZ/G269/CHECKPOINT\0".to_vec();m.extend(&b);for key in &k[2..]{b.extend(key.sign(&m).to_bytes())}b
 };
 let d=std::env::temp_dir().join(format!("quartz-g281-{}",std::process::id()));std::fs::create_dir(&d).unwrap();
 let a=d.join("checkpoints");let b=d.join("rows");let genesis=cp(0,[0;32],&[]);let pin=h(&genesis);std::fs::write(&a,&genesis).unwrap();std::fs::write(&b,[]).unwrap();
 let mut store=Store::open(&a,&b,&c,pin,&[]).unwrap();
 assert!(Store::open(&a,&a,&c,pin,&[]).is_err());
 assert!(Store::open(&a,&b,&c,pin,&[]).is_err());
 let mut e=[1;217];e[..32].copy_from_slice(&c.constitution);e[192..216].fill(0);e[216]=0;
 let mut m=b"QUARTZ/G267/IDENTIFIED-INTERRUPTION\0".to_vec();m.extend(e);let mut row=vec![0;40];row.extend(e);row.extend(k[0].sign(&m).to_bytes());
 let mut m=b"QUARTZ/G268/ROW\0".to_vec();m.extend(c.constitution);m.extend(c.ledger);m.extend(&row);row.extend(k[1].sign(&m).to_bytes());std::fs::write(&b,&row).unwrap();
 let next:[u8;CHECKPOINT]=cp(1,pin,&row).try_into().unwrap();
 assert!(store.append(&next,&[e],[9;32]).is_err());
 let tip=store.append(&next,&[e],pin).unwrap();assert_eq!(tip,h(&next));assert!(store.append(&next,&[e],tip).is_err());drop(store);
 drop(Store::open(&a,&b,&c,tip,&[e]).unwrap());assert!(Store::open(&a,&b,&c,pin,&[e]).is_err());
 OpenOptions::new().append(true).open(&a).unwrap().write_all(&[0]).unwrap();assert!(Store::open(&a,&b,&c,tip,&[e]).is_err());assert_eq!(std::fs::metadata(&a).unwrap().len(),753);assert_eq!(std::fs::read(&b).unwrap(),row);
 std::fs::remove_dir_all(d).unwrap();
 }
}

#[cfg(test)]
mod interruption_tests{
 use super::*;
 use ed25519_dalek::{SigningKey,Signer};
 use std::os::unix::process::ExitStatusExt;
 fn fixture()->(Context,Vec<u8>,Vec<u8>,[u8;217],[u8;CHECKPOINT]){
 let k=[1,2,3,4,5].map(|n|SigningKey::from_bytes(&[n;32]));
 let c=Context{constitution:[6;32],ledger:[7;32],observer:k[0].verifying_key(),writer:k[1].verifying_key(),witnesses:[k[2].verifying_key(),k[3].verifying_key(),k[4].verifying_key()]};
 let cp=|epoch:u64,prev:H,rows:&[u8]|{
 let mut b=vec![0;184];b[..32].copy_from_slice(&c.constitution);b[32..64].copy_from_slice(&c.ledger);b[64..72].copy_from_slice(&((rows.len()/ROW)as u64).to_be_bytes());b[72..80].copy_from_slice(&(rows.len()as u64).to_be_bytes());if !rows.is_empty(){b[80..112].copy_from_slice(&h(&rows[rows.len()-ROW..]))}b[112..144].copy_from_slice(&prev);b[144..152].copy_from_slice(&epoch.to_be_bytes());b[152]=(epoch+1)as u8;let mut m=b"QUARTZ/G269/CHECKPOINT\0".to_vec();m.extend(&b);for key in &k[2..]{b.extend(key.sign(&m).to_bytes())}b
 };
 let mut e=[1;217];e[..32].copy_from_slice(&c.constitution);e[192..216].fill(0);e[216]=0;
 let mut m=b"QUARTZ/G267/IDENTIFIED-INTERRUPTION\0".to_vec();m.extend(e);let mut row=vec![0;40];row.extend(e);row.extend(k[0].sign(&m).to_bytes());
 let mut m=b"QUARTZ/G268/ROW\0".to_vec();m.extend(c.constitution);m.extend(c.ledger);m.extend(&row);row.extend(k[1].sign(&m).to_bytes());
 let g=cp(0,[0;32],&[]);let next=cp(1,h(&g),&row).try_into().unwrap();(c,g,row,e,next)
 }
 #[test]fn writer_child(){
 let Some(d)=std::env::var_os("QUARTZ_G281_DIR")else{return};let d=PathBuf::from(d);
 let(c,g,row,e,next)=fixture();
 let a=d.join("cp");let b=d.join("rows");
 let mut store=Store::open(&a,&b,&c,h(&g),&[]).unwrap();
 std::fs::write(&b,&row).unwrap();
 store.append(&next,&[e],h(&g)).unwrap();
 panic!("expected interruption hook");
 }
 #[test]fn six_actual_process_interruptions(){
 let(c,g,row,e,next)=fixture();
 let base=std::env::temp_dir().join(format!("quartz-g281-kill-{}",std::process::id()));std::fs::create_dir(&base).unwrap();
 for(stage,cut)in [0usize,92,216,376,376,376].into_iter().enumerate(){
 let d=base.join(stage.to_string());std::fs::create_dir(&d).unwrap();
 let a=d.join("cp");let b=d.join("rows");let ready=d.join("ready");std::fs::write(&a,&g).unwrap();std::fs::write(&b,[]).unwrap();
 let mut child=std::process::Command::new(std::env::current_exe().unwrap()).args(["--exact","interruption_tests::writer_child","--nocapture"]).env("QUARTZ_G281_DIR",&d).env("QUARTZ_G281_READY",&ready).env("QUARTZ_G281_STAGE",stage.to_string()).spawn().unwrap();
 let deadline=std::time::Instant::now()+std::time::Duration::from_secs(30);
 loop{
 if std::fs::read(&ready).ok().as_deref()==Some(&[stage as u8]){break}
 if let Some(status)=child.try_wait().unwrap(){panic!("child exited {status}")}
 if std::time::Instant::now()>=deadline{let _=child.kill();let _=child.wait();panic!("interruption timeout")}
 std::thread::sleep(std::time::Duration::from_millis(10));
 }
 child.kill().unwrap();assert_eq!(child.wait().unwrap().signal(),Some(9));
 let mut observed=g.clone();observed.extend(&next[..cut]);assert_eq!(std::fs::read(&a).unwrap(),observed);assert_eq!(std::fs::read(&b).unwrap(),row);
 assert!(Store::open(&a,&b,&c,h(&g),&[e]).is_err());
 if cut==CHECKPOINT{drop(Store::open(&a,&b,&c,h(&next),&[e]).unwrap())}else{assert!(Store::open(&a,&b,&c,h(&next),&[e]).is_err())}
 assert_eq!(std::fs::read(&a).unwrap(),observed);
 println!("G281 SIGKILL stage={stage} suffix={cut} exact readback");
 }
 std::fs::remove_dir_all(base).unwrap();
 }
}
