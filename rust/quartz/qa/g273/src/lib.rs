//! G273 actual inspector adapter. Observation only. .dlw
use quartz_g266::{ArchiveTrust,MixedArchiveIdentity,EvidenceReplay,EvidenceKind,ArchiveAppendDisposition,inspect_identified_interruption};
use quartz_g270::{Context,receipt,RECEIPT};
use sha2::{Digest,Sha256};
use std::{io,path::Path};
type H=[u8;32];
fn bad()->io::Error{io::Error::new(io::ErrorKind::InvalidData,"provenance denied")}
pub fn inventory_commitment(p:&EvidenceReplay)->H{
 let mut h=Sha256::new();h.update(b"QUARTZ/G273/INVENTORY\0");h.update(p.head.count.to_be_bytes());h.update(p.head.tip);h.update((p.bytes as u64).to_be_bytes());h.update(p.digest);h.update((p.largest_frame as u64).to_be_bytes());h.finalize().into()
}
fn disposition(d:ArchiveAppendDisposition)->u8{match d{
 ArchiveAppendDisposition::Absent=>0,ArchiveAppendDisposition::PartialHeader=>1,
 ArchiveAppendDisposition::PartialReceipt=>2,ArchiveAppendDisposition::PartialEvidence=>3,
 ArchiveAppendDisposition::PartialSignature=>4,ArchiveAppendDisposition::CompleteObserved=>5,
 ArchiveAppendDisposition::Conflicting=>6}}
/// Pins and challenge must originate in trusted external context.
/// Observation is a snapshot, not a promise of later source stability.
pub fn observe(path:&Path,t:&ArchiveTrust<'_>,ctx:&Context,p:&MixedArchiveIdentity,identity:&[u8],identity_pin:H,prior:&EvidenceReplay,prior_pin:H,kind:EvidenceKind,inner_receipt:&[u8],evidence:&[u8],inner_sig:[u8;64],candidate_pin:H,challenge:H,sign:impl FnOnce(&[u8])->[u8;64])->io::Result<([u8;RECEIPT],[u8;217])>{
 if challenge==[0;32]||identity_pin==[0;32]||candidate_pin==[0;32]||prior_pin!=inventory_commitment(prior)||ctx.observer==t.observer||ctx.observer==t.authority||ctx.observer==t.anchor||ctx.observer==t.custodian||ctx.observer==t.trust.writer||t.trust.witnesses.contains(&ctx.observer)||ctx.observer==*t.trust.journal_authority||ctx.observer==*t.trust.archive_authority{return Err(bad())}
 let r=inspect_identified_interruption(path,t,ctx.constitution,p,identity,identity_pin,prior,kind,inner_receipt,evidence,inner_sig,candidate_pin)?;
 let mut b=[0;217];b[..32].copy_from_slice(&ctx.constitution);b[32..64].copy_from_slice(&identity_pin);b[64..96].copy_from_slice(&prior_pin);b[96..128].copy_from_slice(&candidate_pin);b[128..160].copy_from_slice(&r.observed_digest);b[160..192].copy_from_slice(&challenge);b[192..200].copy_from_slice(&(prior.bytes as u64).to_be_bytes());b[200..208].copy_from_slice(&(r.observed_bytes as u64).to_be_bytes());b[208..216].copy_from_slice(&(r.candidate_bytes as u64).to_be_bytes());b[216]=disposition(r.disposition);
 let mut m=b"QUARTZ/G267/IDENTIFIED-INTERRUPTION\0".to_vec();m.extend(b);
 let mut out=[0;RECEIPT];out[..217].copy_from_slice(&b);out[217..].copy_from_slice(&sign(&m));
 if !receipt(ctx,&out,&b){return Err(bad())}Ok((out,b))
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn disposition_codes(){use ArchiveAppendDisposition::*;for(i,d)in [Absent,PartialHeader,PartialReceipt,PartialEvidence,PartialSignature,CompleteObserved,Conflicting].into_iter().enumerate(){assert_eq!(disposition(d),i as u8)}}
 #[test]fn inventory_fields(){let mut p=EvidenceReplay{head:quartz_g266::EvidenceHead{count:1,tip:[1;32]},bytes:442,digest:[2;32],largest_frame:442};let old=inventory_commitment(&p);p.bytes+=1;assert_ne!(old,inventory_commitment(&p));p.bytes-=1;assert_eq!(old,inventory_commitment(&p));p.largest_frame+=1;assert_ne!(old,inventory_commitment(&p));}
}
