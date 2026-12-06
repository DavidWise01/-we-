//! G427 twenty-first-family signed interruption receipt. Observation only. .dlw
use quartz_g420::{Trust,ROW,BUDGET};
use quartz_g418::BODY as PRIOR_BODY;
use quartz_g425::inspect;
use ed25519_dalek::{Signature,VerifyingKey};
use std::{io,path::Path};
type H=[u8;32];
pub const BODY:usize=249;
pub const RECEIPT:usize=313;
fn message(b:&[u8])->Vec<u8>{let mut m=b"QUARTZ/G427/RETENTION-INTERRUPTION\0".to_vec();m.extend(b);m}
fn bad()->io::Error{io::Error::new(io::ErrorKind::InvalidData,"twenty-first-family observation denied")}
pub fn verify(key:&VerifyingKey,r:&[u8],expected:&[u8;BODY])->bool{
 if key.is_weak()||r.len()!=RECEIPT||&r[..BODY]!=expected||r[..32]==[0;32]||r[32..64]==[0;32]||r[192..224]==[0;32]{return false}
 let n=|i|u64::from_be_bytes(r[i..i+8].try_into().unwrap());
 let prior=n(224);let observed=n(232);let tail=n(240);
 if prior%ROW as u64!=0||prior>(BUDGET-ROW)as u64||prior.checked_add(tail)!=Some(observed)||tail>ROW as u64{return false}
 let valid=match r[248]{0=>tail==0,1=>(1..8).contains(&tail),2=>(8..40).contains(&tail),3=>(40..353).contains(&tail),4=>(353..417).contains(&tail),5=>tail==417,6=>tail>0,_=>false};
 valid&&Signature::from_slice(&r[BODY..]).is_ok_and(|s|key.verify_strict(&message(expected),&s).is_ok())
}
pub fn observe(path:&Path,t:&Trust,key:&VerifyingKey,prior:&[u8],expected:&[[u8;PRIOR_BODY]],prior_pin:H,candidate:&[u8;ROW],candidate_body:&[u8;PRIOR_BODY],candidate_pin:H,challenge:H,sign:impl FnOnce(&[u8])->[u8;64])->io::Result<([u8;RECEIPT],[u8;BODY])>{
 if key.is_weak()||key==&t.observer||key==&t.writer||challenge==[0;32]{return Err(bad())}
 let x=inspect(path,t,prior,expected,prior_pin,candidate,candidate_body,candidate_pin)?;
 let mut b=[0;BODY];
 for(i,v)in [t.constitution,t.retention_ledger,x.prior_head,x.prior_digest,x.candidate_pin,x.observed_digest,challenge].iter().enumerate(){b[i*32..(i+1)*32].copy_from_slice(v)}
 for(i,v)in [x.prior_bytes,x.observed_bytes,x.suffix_bytes].iter().enumerate(){b[224+i*8..232+i*8].copy_from_slice(&(*v as u64).to_be_bytes())}
 b[248]=x.code;let mut r=[0;RECEIPT];r[..BODY].copy_from_slice(&b);r[BODY..].copy_from_slice(&sign(&message(&b)));
 if !verify(key,&r,&b){return Err(bad())}Ok((r,b))
}
#[cfg(test)]
mod tests{
use super::*;use ed25519_dalek::{SigningKey,Signer};
fn fixture(n:u64,code:u8)->[u8;BODY]{let mut b=[1;BODY];b[224..232].copy_from_slice(&417u64.to_be_bytes());b[232..240].copy_from_slice(&(417+n).to_be_bytes());b[240..248].copy_from_slice(&n.to_be_bytes());b[248]=code;b}
fn sign(k:&SigningKey,b:&[u8;BODY])->Vec<u8>{let mut r=b.to_vec();r.extend(k.sign(&message(b)).to_bytes());r}
#[test]fn canonical_prefixes(){
 let k=SigningKey::from_bytes(&[11;32]);let key=k.verifying_key();
 for n in 0..=417{let code=match n{0=>0,1..=7=>1,8..=39=>2,40..=352=>3,353..=416=>4,_=>5};let b=fixture(n,code);assert!(verify(&key,&sign(&k,&b),&b));}
 let b=fixture(100,6);assert!(verify(&key,&sign(&k,&b),&b));
}
#[test]fn fail_closed(){
 let k=SigningKey::from_bytes(&[11;32]);let key=k.verifying_key();let b=fixture(100,3);let r=sign(&k,&b);
 for cut in 0..RECEIPT{assert!(!verify(&key,&r[..cut],&b))}
 let mut altered=r.clone();altered[RECEIPT-1]^=1;assert!(!verify(&key,&altered,&b));
 assert!(!verify(&SigningKey::from_bytes(&[12;32]).verifying_key(),&r,&b));
 for (n,c) in [(0,6),(418,5),(100,5),(417,7)]{let b=fixture(n,c);assert!(!verify(&key,&sign(&k,&b),&b));}
 // Shared valid body isolates signature domain separation from row-width differences.
 let mut shared=fixture(100,3);shared[224..232].fill(0);shared[232..240].copy_from_slice(&100u64.to_be_bytes());
 let twenty_first=sign(&k,&shared);assert!(verify(&key,&twenty_first,&shared));
 let legacy:[(&[u8],fn(&VerifyingKey,&[u8],&[u8;BODY])->bool);15]=[
 (b"QUARTZ/G291/RETENTION-INTERRUPTION\0",quartz_g291::verify),
 (b"QUARTZ/G300/RETENTION-INTERRUPTION\0",quartz_g300::verify),
 (b"QUARTZ/G309/RETENTION-INTERRUPTION\0",quartz_g309::verify),
 (b"QUARTZ/G318/RETENTION-INTERRUPTION\0",quartz_g318::verify),
 (b"QUARTZ/G327/RETENTION-INTERRUPTION\0",quartz_g327::verify),
 (b"QUARTZ/G337/RETENTION-INTERRUPTION\0",quartz_g337::verify),
 (b"QUARTZ/G346/RETENTION-INTERRUPTION\0",quartz_g346::verify),
 (b"QUARTZ/G355/RETENTION-INTERRUPTION\0",quartz_g355::verify),
 (b"QUARTZ/G364/RETENTION-INTERRUPTION\0",quartz_g364::verify),
 (b"QUARTZ/G373/RETENTION-INTERRUPTION\0",quartz_g373::verify),
 (b"QUARTZ/G382/RETENTION-INTERRUPTION\0",quartz_g382::verify),
 (b"QUARTZ/G391/RETENTION-INTERRUPTION\0",quartz_g391::verify),
 (b"QUARTZ/G400/RETENTION-INTERRUPTION\0",quartz_g400::verify),
 (b"QUARTZ/G409/RETENTION-INTERRUPTION\0",quartz_g409::verify),
 (b"QUARTZ/G418/RETENTION-INTERRUPTION\0",quartz_g418::verify)];
 for (domain,old_verify) in legacy{
 let mut m=domain.to_vec();m.extend(shared);let mut old=shared.to_vec();old.extend(k.sign(&m).to_bytes());
 assert!(old_verify(&key,&old,&shared));assert!(!verify(&key,&old,&shared));assert!(!old_verify(&key,&twenty_first,&shared));
 }
 let mut b=fixture(100,3);b[192..224].fill(0);assert!(!verify(&key,&sign(&k,&b),&b));
}
}
