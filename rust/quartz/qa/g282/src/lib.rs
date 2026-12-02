//! G282 read-only signed checkpoint interruption observations. .dlw
use quartz_g270::{Context,CHECKPOINT,ROW,LIMIT};
use quartz_g277::{succession,CHECKPOINT_BUDGET};
use ed25519_dalek::{Signature,VerifyingKey};
use sha2::{Sha256,Digest};
use std::{fs::{File,OpenOptions},io::{self,Read,Seek,SeekFrom},path::Path};
use std::os::unix::fs::{MetadataExt,OpenOptionsExt};
type H=[u8;32];
pub const BODY:usize=281;
pub const RECEIPT:usize=345;
fn h(b:&[u8])->H{Sha256::digest(b).into()}
fn bad()->io::Error{io::Error::new(io::ErrorKind::InvalidData,"checkpoint observation denied")}
fn read(f:&mut File,cap:usize)->io::Result<Vec<u8>>{f.seek(SeekFrom::Start(0))?;let mut b=Vec::new();f.take((cap+1)as u64).read_to_end(&mut b)?;if b.len()>cap{return Err(bad())}Ok(b)}
fn id(f:&File)->io::Result<(u64,u64)>{let m=f.metadata()?;if !m.is_file(){return Err(bad())}Ok((m.dev(),m.ino()))}
fn attached(p:&Path,f:&File)->io::Result<bool>{let m=std::fs::symlink_metadata(p)?;Ok(m.is_file()&&(m.dev(),m.ino())==id(f)?)}
fn message(b:&[u8])->Vec<u8>{let mut m=b"QUARTZ/G282/CHECKPOINT-INTERRUPTION\0".to_vec();m.extend(b);m}
fn classify(t:&[u8],candidate:&[u8])->u8{if !candidate.starts_with(t){6}else if t.is_empty(){0}else if t.len()<184{1}else if t.len()<248{2}else if t.len()<312{3}else if t.len()<376{4}else{5}}
pub fn verify(key:&VerifyingKey,r:&[u8],expected:&[u8;BODY])->bool{
 if key.is_weak()||r.len()!=RECEIPT||&r[..BODY]!=expected||r[280]>6{return false}
 let n=|i|u64::from_be_bytes(r[i..i+8].try_into().unwrap());
 let prior=n(256);let observed=n(264);let tail=n(272);
 if prior==0||prior%376!=0||prior.checked_add(tail)!=Some(observed)||observed>CHECKPOINT_BUDGET as u64||tail>376||r[224..256]==[0;32]{return false}
 let valid=match r[280]{0=>tail==0,1=>(1..184).contains(&tail),2=>(184..248).contains(&tail),3=>(248..312).contains(&tail),4=>(312..376).contains(&tail),5=>tail==376,6=>tail>0,_=>false};
 valid&&Signature::from_slice(&r[BODY..]).is_ok_and(|s|key.verify_strict(&message(expected),&s).is_ok())
}
/// Expected prior and candidate pins must be retained independently of the observed paths.
/// No synchronization-stage assertion is inferred from bytes.
pub fn observe(cp:&Path,rows:&Path,c:&Context,observer:&VerifyingKey,prior:&[u8],prior_pin:H,candidate:&[u8;CHECKPOINT],candidate_pin:H,expected:&[[u8;217]],challenge:H,sign:impl FnOnce(&[u8])->[u8;64])->io::Result<([u8;RECEIPT],[u8;BODY])>{
 if observer.is_weak()||observer==&c.observer||observer==&c.writer||c.witnesses.contains(observer)||challenge==[0;32]||prior.is_empty()||prior.len()%CHECKPOINT!=0||prior.len()+CHECKPOINT>CHECKPOINT_BUDGET||h(&prior[prior.len()-CHECKPOINT..])!=prior_pin||h(candidate)!=candidate_pin||expected.len()>LIMIT{return Err(bad())}
 let open=|p:&Path|OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW|libc::O_NONBLOCK).open(p);
 let mut a=open(cp)?;let mut b=open(rows)?;if id(&a)?==id(&b)?{return Err(bad())}
 b.try_lock_shared().map_err(io::Error::from)?;a.try_lock_shared().map_err(io::Error::from)?;
 let actual=read(&mut a,CHECKPOINT_BUDGET)?;let raw=read(&mut b,ROW*LIMIT)?;
 if !actual.starts_with(prior)||actual.len()-prior.len()>CHECKPOINT{return Err(bad())}
 let mut full=prior.to_vec();full.extend(candidate);
 if succession(c,&full,candidate_pin,&raw,expected)!=Some(candidate_pin){return Err(bad())}
 if read(&mut a,CHECKPOINT_BUDGET)?!=actual||read(&mut b,ROW*LIMIT)?!=raw||!attached(cp,&a)?||!attached(rows,&b)?{return Err(bad())}
 let mut body=[0;BODY];
 for(i,v)in [c.constitution,c.ledger,prior_pin,h(prior),candidate_pin,h(&actual),h(&raw),challenge].iter().enumerate(){body[i*32..(i+1)*32].copy_from_slice(v)}
 body[256..264].copy_from_slice(&(prior.len()as u64).to_be_bytes());body[264..272].copy_from_slice(&(actual.len()as u64).to_be_bytes());body[272..280].copy_from_slice(&((actual.len()-prior.len())as u64).to_be_bytes());body[280]=classify(&actual[prior.len()..],candidate);
 let mut out=[0;RECEIPT];out[..BODY].copy_from_slice(&body);out[BODY..].copy_from_slice(&sign(&message(&body)));
 if !verify(observer,&out,&body){return Err(bad())}Ok((out,body))
}
#[cfg(test)]
mod tests{
 use super::*;
 use ed25519_dalek::{SigningKey,Signer};
 #[test]fn all_prefix_codes(){let c=[7;376];let mut counts=[0;7];for n in 0..=376{counts[classify(&c[..n],&c)as usize]+=1}assert_eq!(counts,[1,183,64,64,64,1,0]);assert_eq!(classify(&[8],&c),6);}
 #[test]fn signed_envelope(){let k=SigningKey::from_bytes(&[9;32]);let mut b=[1;BODY];b[256..264].copy_from_slice(&376u64.to_be_bytes());b[264..272].copy_from_slice(&468u64.to_be_bytes());b[272..280].copy_from_slice(&92u64.to_be_bytes());b[280]=1;let mut r=b.to_vec();r.extend(k.sign(&message(&b)).to_bytes());assert!(verify(&k.verifying_key(),&r,&b));r[100]^=1;assert!(!verify(&k.verifying_key(),&r,&b));}
}
