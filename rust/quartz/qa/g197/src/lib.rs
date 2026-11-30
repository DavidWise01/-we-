//! G197 bounded three-witness checkpoint evidence. .dlw
//! In-memory evidence only. Distinct keys do not establish independent custody.
use ed25519_dalek::{Signature,VerifyingKey};
use std::collections::BTreeMap;
pub type Digest=[u8;32];
#[derive(Clone,Debug,PartialEq,Eq,PartialOrd,Ord)]
pub struct Claim{pub records:u16,pub prefix:Digest}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Receipt{pub witness:usize,pub claim:Claim,pub signature:[u8;64]}
#[derive(Debug,PartialEq,Eq)]
pub enum Reject{Identity,Signature,Bounds,Duplicate,Capacity}
#[derive(Debug,PartialEq,Eq)]
pub enum Status{Incomplete,Agreement,Contradiction}
pub struct Council{keys:[VerifyingKey;3],ledger:Digest,genesis:Digest,journal_key:Digest,evidence:BTreeMap<u16,Vec<Receipt>>,count:usize}
pub fn message(ledger:Digest,genesis:Digest,journal_key:Digest,claim:&Claim)->Vec<u8>{
 let mut m=b"QUARTZ/G197/WITNESS\0".to_vec();
 m.extend(ledger);m.extend(genesis);m.extend(journal_key);m.extend(claim.records.to_be_bytes());m.extend(claim.prefix);m
}
impl Council{
 pub fn new(keys:[VerifyingKey;3],ledger:Digest,genesis:Digest,journal_key:Digest)->Result<Self,Reject>{
  if keys[0]==keys[1]||keys[0]==keys[2]||keys[1]==keys[2]||keys.iter().any(|k|k.is_weak()||k.as_bytes()==&journal_key)||ledger==[0;32]||genesis==[0;32]||journal_key==[0;32]{return Err(Reject::Identity)}
  Ok(Self{keys,ledger,genesis,journal_key,evidence:BTreeMap::new(),count:0})
 }
 pub fn observe(&mut self,r:Receipt)->Result<Status,Reject>{
  if r.claim.records>256||r.claim.prefix==[0;32]{return Err(Reject::Bounds)}
  let key=self.keys.get(r.witness).ok_or(Reject::Identity)?;
  key.verify_strict(&message(self.ledger,self.genesis,self.journal_key,&r.claim),&Signature::from_bytes(&r.signature)).map_err(|_|Reject::Signature)?;
  if self.evidence.get(&r.claim.records).is_some_and(|v|v.iter().any(|x|x.witness==r.witness&&x.claim==r.claim)){return Err(Reject::Duplicate)}
  if self.count>=768{return Err(Reject::Capacity)}
  let n=r.claim.records;self.evidence.entry(n).or_default().push(r);self.count+=1;Ok(self.status(n))
 }
 pub fn status(&self,n:u16)->Status{
  let Some(v)=self.evidence.get(&n) else{return Status::Incomplete};
  if v.iter().any(|x|x.claim!=v[0].claim){return Status::Contradiction}
  if v.len()==3{Status::Agreement}else{Status::Incomplete}
 }
 pub fn retained(&self,n:u16)->&[Receipt]{self.evidence.get(&n).map(Vec::as_slice).unwrap_or(&[])}
 pub fn qualifies(&self,claim:&Claim,minimum:u16)->bool{
  claim.records>=minimum&&self.status(claim.records)==Status::Agreement&&self.retained(claim.records)[0].claim==*claim
 }
}
#[cfg(test)]
mod tests{
 use super::*;use ed25519_dalek::{SigningKey,Signer};
 fn keys()->[SigningKey;3]{[1,2,3].map(|n|SigningKey::from_bytes(&[n;32]))}
 fn council(k:&[SigningKey;3])->Council{Council::new(k.each_ref().map(|x|x.verifying_key()),[7;32],[8;32],[9;32]).unwrap()}
 fn receipt(k:&SigningKey,i:usize,n:u16,d:u8)->Receipt{let claim=Claim{records:n,prefix:[d;32]};let signature=k.sign(&message([7;32],[8;32],[9;32],&claim)).to_bytes();Receipt{witness:i,claim,signature}}
 #[test]fn unanimous(){let k=keys();let mut c=council(&k);for i in 0..3{assert_eq!(c.observe(receipt(&k[i],i,4,5)),Ok(if i==2{Status::Agreement}else{Status::Incomplete}));}assert!(c.qualifies(&Claim{records:4,prefix:[5;32]},4));assert!(!c.qualifies(&Claim{records:4,prefix:[5;32]},5));}
 #[test]fn repeated_key(){let k=keys();assert!(Council::new([k[0].verifying_key();3],[7;32],[8;32],[9;32]).is_err());}
 #[test]fn duplicate_receipt(){let k=keys();let mut c=council(&k);let r=receipt(&k[0],0,4,5);c.observe(r.clone()).unwrap();assert_eq!(c.observe(r),Err(Reject::Duplicate));assert_eq!(c.retained(4).len(),1);}
 #[test]fn contradiction_after_agreement(){let k=keys();let mut c=council(&k);for i in 0..3{c.observe(receipt(&k[i],i,4,5)).unwrap();}assert_eq!(c.observe(receipt(&k[0],0,4,6)),Ok(Status::Contradiction));assert_eq!(c.retained(4).len(),4);assert!(!c.qualifies(&Claim{records:4,prefix:[5;32]},4));}
 #[test]fn false_identity(){let k=keys();let mut c=council(&k);assert_eq!(c.observe(receipt(&k[0],1,4,5)),Err(Reject::Signature));assert!(c.retained(4).is_empty());}
 #[test]fn different_positions(){let k=keys();let mut c=council(&k);c.observe(receipt(&k[0],0,4,5)).unwrap();c.observe(receipt(&k[1],1,6,6)).unwrap();assert_eq!(c.status(4),Status::Incomplete);assert_eq!(c.status(6),Status::Incomplete);}
}
