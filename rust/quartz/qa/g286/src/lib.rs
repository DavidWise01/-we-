//! G286 bounded incremental verification index. No filesystem mutation. .dlw
use quartz_g284::{Trust,message,replay,ROW,LIMIT,BUDGET};
use quartz_g282::{verify,BODY,RECEIPT};
use ed25519_dalek::Signature;
use sha2::{Digest,Sha256};
use std::collections::BTreeSet;
type H=[u8;32];
fn h(b:&[u8])->H{Sha256::digest(b).into()}
pub struct Index<'a>{trust:&'a Trust,tip:H,count:usize,seen:BTreeSet<H>}
impl<'a> Index<'a>{
 /// Rebuild from externally expected bodies and a pinned historical head.
 pub fn restore(t:&'a Trust,rows:&[u8],expected:&[[u8;BODY]],pin:H)->Option<Self>{
 if replay(t,rows,expected)!=Some(pin){return None}
 let seen=expected.iter().map(|b|b[224..256].try_into().unwrap()).collect();
 Some(Self{trust:t,tip:pin,count:expected.len(),seen})
 }
 pub fn head(&self)->H{self.tip}
 pub fn count(&self)->usize{self.count}
 /// Admission of immutable caller-supplied row bytes; not a disk commit.
 pub fn admit(&mut self,r:&[u8;ROW],b:&[u8;BODY],prior:H)->Option<H>{
 if self.count>=LIMIT||prior!=self.tip||r[..8]!=(self.count as u64).to_be_bytes()||r[8..40]!=self.tip||b[..32]!=self.trust.constitution||b[32..64]!=self.trust.source_ledger{return None}
 let challenge:H=b[224..256].try_into().ok()?;
 if self.seen.contains(&challenge)||!verify(&self.trust.observer,&r[40..40+RECEIPT],b)||!Signature::from_slice(&r[40+RECEIPT..]).is_ok_and(|s|self.trust.writer.verify_strict(&message(self.trust,&r[..40+RECEIPT]),&s).is_ok()){return None}
 self.seen.insert(challenge);self.tip=h(r);self.count+=1;Some(self.tip)
 }
 pub fn bytes(&self)->usize{self.count*ROW}
 pub fn remaining(&self)->usize{BUDGET-self.bytes()}
}
#[cfg(test)]
mod tests{
use super::*;use ed25519_dalek::{SigningKey,Signer};
#[test]fn exact_capacity_and_parity(){
 let o=SigningKey::from_bytes(&[1;32]);let w=SigningKey::from_bytes(&[2;32]);
 let t=Trust{constitution:[3;32],source_ledger:[4;32],retention_ledger:[5;32],observer:o.verifying_key(),writer:w.verifying_key()};
 let make=|i:usize,prior:H,challenge:usize|{
 let mut b=[1;BODY];b[..32].copy_from_slice(&t.constitution);b[32..64].copy_from_slice(&t.source_ledger);b[224..232].copy_from_slice(&(challenge as u64+1).to_be_bytes());b[256..264].copy_from_slice(&376u64.to_be_bytes());b[264..272].copy_from_slice(&376u64.to_be_bytes());b[272..280].fill(0);b[280]=0;
 let mut m=b"QUARTZ/G282/CHECKPOINT-INTERRUPTION\0".to_vec();m.extend(b);let mut r=(i as u64).to_be_bytes().to_vec();r.extend(prior);r.extend(b);r.extend(o.sign(&m).to_bytes());r.extend(w.sign(&message(&t,&r)).to_bytes());(r.try_into().unwrap(),b)
 };
 let mut index=Index::restore(&t,&[],&[],[0;32]).unwrap();let mut raw=Vec::new();let mut expected=Vec::new();
 for i in 0..LIMIT{
 let prior=index.head();let(r,b)=make(i,prior,i);
 if i==1{let(dup,db)=make(i,prior,0);assert!(index.admit(&dup,&db,prior).is_none());assert_eq!(index.count(),i);}
 if i==2{let mut bad=r;bad[ROW-1]^=1;assert!(index.admit(&bad,&b,prior).is_none());assert_eq!(index.head(),prior);}
 assert_eq!(index.admit(&r,&b,prior),Some(h(&r)));raw.extend(r);expected.push(b);
 }
 assert_eq!(index.count(),8192);assert_eq!(index.bytes(),3678208);assert_eq!(index.remaining(),0);
 let pin=index.head();let(r,b)=make(LIMIT,pin,LIMIT);assert!(index.admit(&r,&b,pin).is_none());assert_eq!(index.head(),pin);
 assert_eq!(replay(&t,&raw,&expected),Some(pin));
 let restored=Index::restore(&t,&raw,&expected,pin).unwrap();assert_eq!(restored.count(),LIMIT);assert_eq!(restored.head(),pin);
 assert!(Index::restore(&t,&raw,&expected,[0;32]).is_none());
 let d=std::env::temp_dir().join(format!("g286-{}",std::process::id()));std::fs::create_dir(&d).unwrap();let p=d.join("ledger");let s=d.join("source");std::fs::write(&p,&raw).unwrap();std::fs::write(&s,b"sealed").unwrap();
 let mut store=quartz_g284::Store::open(&p,&s,&t,&expected,pin).unwrap();assert!(store.retain(&r,b,pin).is_err());drop(store);assert_eq!(std::fs::read(&p).unwrap(),raw);assert_eq!(std::fs::read(&s).unwrap(),b"sealed");std::fs::remove_dir_all(d).unwrap();
 }
}
