//! G398 read-only seventeenth-family interruption inspector. .dlw
use quartz_g393::{Trust,ROW,LIMIT,BUDGET,replay};
use quartz_g391::BODY;
use quartz_g395::Index;
use sha2::{Digest,Sha256};
use std::{fs::{File,OpenOptions},io::{self,Read,Seek,SeekFrom},path::Path};
use std::os::unix::fs::{MetadataExt,OpenOptionsExt};
type H=[u8;32];
fn h(b:&[u8])->H{Sha256::digest(b).into()}
fn bad()->io::Error{io::Error::new(io::ErrorKind::InvalidData,"retention observation denied")}
fn scan(f:&mut File)->io::Result<Vec<u8>>{f.seek(SeekFrom::Start(0))?;let mut b=Vec::new();f.take((BUDGET+1)as u64).read_to_end(&mut b)?;if b.len()>BUDGET{return Err(bad())}Ok(b)}
fn attached(p:&Path,f:&File)->io::Result<bool>{let a=std::fs::symlink_metadata(p)?;let b=f.metadata()?;Ok(a.is_file()&&b.is_file()&&a.dev()==b.dev()&&a.ino()==b.ino())}
#[derive(Debug,PartialEq,Eq)]
pub struct Observation{pub prior_head:H,pub prior_digest:H,pub candidate_pin:H,pub observed_digest:H,pub prior_bytes:usize,pub observed_bytes:usize,pub suffix_bytes:usize,pub code:u8}
pub fn classify(s:&[u8],r:&[u8;ROW])->Option<u8>{
 if s.len()>ROW{return None}Some(if !r.starts_with(s){6}else{match s.len(){0=>0,1..=7=>1,8..=39=>2,40..=352=>3,353..=416=>4,417=>5,_=>return None}})
}
/// Caller-held historical and candidate commitments are trust inputs.
/// This observes bytes, not the writer's synchronization or index state.
pub fn inspect(path:&Path,t:&Trust,prior:&[u8],expected:&[[u8;BODY]],prior_pin:H,candidate:&[u8;ROW],body:&[u8;BODY],candidate_pin:H)->io::Result<Observation>{
 if expected.len()>=LIMIT||prior.len()>BUDGET-ROW||h(candidate)!=candidate_pin||replay(t,prior,expected)!=Some(prior_pin){return Err(bad())}
 let mut index=Index::restore(t,prior,expected,prior_pin).ok_or_else(bad)?;
 if index.admit(candidate,body,prior_pin)!=Some(candidate_pin){return Err(bad())}
 let mut f=OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW|libc::O_NONBLOCK).open(path)?;
 if !f.metadata()?.is_file(){return Err(bad())}f.try_lock_shared().map_err(io::Error::from)?;
 let observed=scan(&mut f)?;
 if !observed.starts_with(prior)||scan(&mut f)?!=observed||!attached(path,&f)?{return Err(bad())}
 let suffix=&observed[prior.len()..];let code=classify(suffix,candidate).ok_or_else(bad)?;
 Ok(Observation{prior_head:prior_pin,prior_digest:h(prior),candidate_pin,observed_digest:h(&observed),prior_bytes:prior.len(),observed_bytes:observed.len(),suffix_bytes:suffix.len(),code})
}
#[cfg(test)]
mod tests{
use super::*;use ed25519_dalek::{SigningKey,Signer};use quartz_g393::message;
#[test]fn exhaustive_filesystem_observation(){
 let o=SigningKey::from_bytes(&[1;32]);let w=SigningKey::from_bytes(&[2;32]);
 let t=Trust{constitution:[3;32],source_ledger:[4;32],retention_ledger:[5;32],observer:o.verifying_key(),writer:w.verifying_key()};
 let make=|i:u64,prior:H|->([u8;ROW],[u8;BODY]){
 let mut b=[1;BODY];b[..32].copy_from_slice(&t.constitution);b[32..64].copy_from_slice(&t.source_ledger);b[192..200].copy_from_slice(&(i+1).to_be_bytes());b[224..232].copy_from_slice(&417u64.to_be_bytes());b[232..240].copy_from_slice(&417u64.to_be_bytes());b[240..248].fill(0);b[248]=0;
 let mut m=b"QUARTZ/G391/RETENTION-INTERRUPTION\0".to_vec();m.extend(b);let mut r=i.to_be_bytes().to_vec();r.extend(prior);r.extend(b);r.extend(o.sign(&m).to_bytes());r.extend(w.sign(&message(&t,&r)).to_bytes());(r.try_into().unwrap(),b)
 };
 let(a,b)=make(0,[0;32]);let(c,e)=make(1,h(&a));let pin=h(&c);
 let d=std::env::temp_dir().join(format!("g398-{}",std::process::id()));std::fs::create_dir(&d).unwrap();let p=d.join("ledger");let mut counts=[0;7];
 for n in 0..=ROW{
 let mut raw=a.to_vec();raw.extend(&c[..n]);std::fs::write(&p,&raw).unwrap();
 let x=inspect(&p,&t,&a,&[b],h(&a),&c,&e,pin).unwrap();
 let code=match n{0=>0,1..=7=>1,8..=39=>2,40..=352=>3,353..=416=>4,_=>5};
 assert_eq!(x.code,code);counts[code as usize]+=1;assert_eq!(x.suffix_bytes,n);assert_eq!(x.observed_digest,h(&raw));assert_eq!(std::fs::read(&p).unwrap(),raw);
 }
 assert_eq!(counts,[1,7,32,313,64,1,0]);
 let mut raw=a.to_vec();raw.extend(&c[..100]);raw[ROW]^=1;std::fs::write(&p,&raw).unwrap();
 assert_eq!(inspect(&p,&t,&a,&[b],h(&a),&c,&e,pin).unwrap().code,6);
 assert!(inspect(&p,&t,&a,&[b],h(&a),&c,&e,[9;32]).is_err());
 assert!(inspect(&p,&t,&a,&[b],[9;32],&c,&e,pin).is_err());
 raw[0]^=1;std::fs::write(&p,&raw).unwrap();assert!(inspect(&p,&t,&a,&[b],h(&a),&c,&e,pin).is_err());assert_eq!(std::fs::read(&p).unwrap(),raw);
 std::fs::remove_dir_all(d).unwrap();
}
}
