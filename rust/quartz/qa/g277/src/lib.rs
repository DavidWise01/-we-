//! G277 bounded checkpoint succession verifier. Observation only. .dlw
use quartz_g270::{Context,checkpoint,ROW,CHECKPOINT,LIMIT};
use sha2::{Digest,Sha256};
use std::collections::BTreeSet;
type H=[u8;32];
pub const CHECKPOINT_LIMIT:usize=1024;
pub const CHECKPOINT_BUDGET:usize=CHECKPOINT_LIMIT*CHECKPOINT;
fn h(b:&[u8])->H{Sha256::digest(b).into()}
fn n(b:&[u8])->u64{u64::from_be_bytes(b.try_into().unwrap())}
/// Verifies a complete bounded checkpoint history against an external final pin.
/// The external pin must be independently retained; this function cannot prove that.
pub fn succession(c:&Context,history:&[u8],external:H,rows:&[u8],expected:&[[u8;217]])->Option<H>{
 if history.is_empty()||history.len()>CHECKPOINT_BUDGET||history.len()%CHECKPOINT!=0||rows.len()%ROW!=0||rows.len()/ROW>LIMIT||rows.len()/ROW!=expected.len(){return None}
 let mut prev=[0;32];let mut count=0usize;let mut challenges=BTreeSet::new();
 for (epoch,cp) in history.chunks_exact(CHECKPOINT).enumerate(){
 let next=usize::try_from(n(&cp[64..72])).ok()?;
 if next>expected.len()||(epoch==0&&next!=0)||(epoch>0&&next<=count)||!challenges.insert(&cp[152..184]){return None}
 let pin=h(cp);
 if !checkpoint(c,cp,pin,epoch as u64,prev,&rows[..next*ROW],&expected[..next]){return None}
 count=next;prev=pin;
 }
 if prev!=external||count!=expected.len(){return None}Some(prev)
}
#[cfg(test)]
mod tests{
 use super::*;use ed25519_dalek::{SigningKey,Signer};
 fn cp(c:&Context,k:&[SigningKey;5],epoch:u64,prev:H,rows:&[u8],challenge:u8)->Vec<u8>{
 let mut b=vec![0;184];b[..32].copy_from_slice(&c.constitution);b[32..64].copy_from_slice(&c.ledger);
 b[64..72].copy_from_slice(&((rows.len()/ROW)as u64).to_be_bytes());b[72..80].copy_from_slice(&(rows.len()as u64).to_be_bytes());
 if !rows.is_empty(){b[80..112].copy_from_slice(&h(&rows[rows.len()-ROW..]));}
 b[112..144].copy_from_slice(&prev);b[144..152].copy_from_slice(&epoch.to_be_bytes());b[152]=challenge;
 let mut m=b"QUARTZ/G269/CHECKPOINT\0".to_vec();m.extend(&b);for key in &k[2..]{b.extend(key.sign(&m).to_bytes())}b
 }
 #[test]fn anchored_succession(){
 let k=[1,2,3,4,5].map(|n|SigningKey::from_bytes(&[n;32]));
 let c=Context{constitution:[6;32],ledger:[7;32],observer:k[0].verifying_key(),writer:k[1].verifying_key(),witnesses:[k[2].verifying_key(),k[3].verifying_key(),k[4].verifying_key()]};
 let mut e=[1;217];e[..32].copy_from_slice(&c.constitution);e[192..216].fill(0);e[216]=0;
 let mut m=b"QUARTZ/G267/IDENTIFIED-INTERRUPTION\0".to_vec();m.extend(e);
 let mut row=vec![0;40];row.extend(e);row.extend(k[0].sign(&m).to_bytes());
 let mut m=b"QUARTZ/G268/ROW\0".to_vec();m.extend(c.constitution);m.extend(c.ledger);m.extend(&row);row.extend(k[1].sign(&m).to_bytes());
 let genesis=cp(&c,&k,0,[0;32],&[],1);let g=h(&genesis);let next=cp(&c,&k,1,g,&row,2);let pin=h(&next);
 let mut history=genesis.clone();history.extend(&next);
 assert_eq!(succession(&c,&history,pin,&row,&[e]),Some(pin));
 assert!(succession(&c,&genesis,pin,&[],&[]).is_none());
 // Negative control: replacing BOTH the trusted external pin and history defeats this verifier.
 assert_eq!(succession(&c,&genesis,g,&[],&[]),Some(g));
 assert!(succession(&c,&history,pin,&[],&[]).is_none());
 let mut torn=history.clone();torn.pop();assert!(succession(&c,&torn,pin,&row,&[e]).is_none());
 let mut corrupt=history.clone();corrupt[CHECKPOINT+200]^=1;assert!(succession(&c,&corrupt,pin,&row,&[e]).is_none());
 let mut wrong=genesis.clone();let foreign=cp(&c,&k,1,[9;32],&row,2);wrong.extend(&foreign);assert!(succession(&c,&wrong,h(&foreign),&row,&[e]).is_none());
 let mut repeat=genesis.clone();let same=cp(&c,&k,1,g,&row,1);repeat.extend(&same);assert!(succession(&c,&repeat,h(&same),&row,&[e]).is_none());
 let mut flat=genesis.clone();let noadvance=cp(&c,&k,1,g,&[],2);flat.extend(&noadvance);assert!(succession(&c,&flat,h(&noadvance),&[],&[]).is_none());
 }
}
