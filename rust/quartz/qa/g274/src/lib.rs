//! G274 exhaustive fixture harness; only disposable fixture paths may be supplied. .dlw
use quartz_g266::{ArchiveTrust,MixedArchiveIdentity,EvidenceReplay,EvidenceKind};
use quartz_g270::{Context,receipt};
use quartz_g273::{observe,inventory_commitment};
use sha2::{Digest,Sha256};
use std::{io,path::Path,fs::OpenOptions,io::Write};
type H=[u8;32];
fn hash(b:&[u8])->H{Sha256::digest(b).into()}
fn bad()->io::Error{io::Error::new(io::ErrorKind::InvalidData,"fracture mismatch")}
fn expected(n:usize,w:usize,r:usize)->u8{if n==0{0}else if n<89{1}else if n<89+r{2}else if n<w-64{3}else if n<w{4}else{5}}
/// Baseline and frame must be authentic frozen fixtures; create_new prevents overwriting existing paths.
pub fn qualify(dir:&Path,t:&ArchiveTrust<'_>,ctx:&Context,p:&MixedArchiveIdentity,identity:&[u8],ip:H,prior:&EvidenceReplay,kind:EvidenceKind,inner:&[u8],evidence:&[u8],sig:[u8;64],baseline:&[u8],frame:&[u8],sign:impl Fn(&[u8])->[u8;64])->io::Result<usize>{
 let width=match kind{EvidenceKind::ArchivedAttempt|EvidenceKind::Finality=>289,EvidenceKind::Succession=>321};
 if inner.len()!=width||frame.len()!=89+width+evidence.len()+64||baseline.len()!=prior.bytes||hash(baseline)!=prior.digest||frame.len()>16384{return Err(bad())}
 let pin=hash(frame);let pp=inventory_commitment(prior);
 for n in 0..=frame.len(){
 let path=dir.join(format!("fracture-{n}.bin"));
 let mut f=OpenOptions::new().write(true).create_new(true).open(&path)?;
 f.write_all(baseline)?;f.write_all(&frame[..n])?;f.sync_all()?;drop(f);
 let mut ch=b"QUARTZ/G274/FRACTURE\0".to_vec();ch.extend(ip);ch.extend(pin);ch.extend((n as u64).to_be_bytes());
 let (r,b)=observe(&path,t,ctx,p,identity,ip,prior,pp,kind,inner,evidence,sig,pin,hash(&ch),|m|sign(m))?;
 let mut bytes=baseline.to_vec();bytes.extend(&frame[..n]);
 if !receipt(ctx,&r,&b)||b[216]!=expected(n,frame.len(),width)||b[128..160]!=hash(&bytes)||b[208..216]!=(n as u64).to_be_bytes()||std::fs::read(&path)?!=bytes{return Err(bad())}
 std::fs::remove_file(&path)?;
 }
 Ok(frame.len()+1)
}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn independent_boundary_oracle(){
 for r in [289,321]{let w=89+r+17+64;let mut counts=[0;6];for n in 0..=w{counts[expected(n,w,r)as usize]+=1}assert_eq!(counts,[1,88,r,17,64,1]);}
 }
}
