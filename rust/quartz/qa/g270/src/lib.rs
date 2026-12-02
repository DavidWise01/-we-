//! G270 fixed-width verification core. Observation only. .dlw
use ed25519_dalek::{Signature,VerifyingKey};
use sha2::{Digest,Sha256};
use std::collections::BTreeSet;
pub const RECEIPT:usize=281;
pub const ROW:usize=385;
pub const CHECKPOINT:usize=376;
pub const LIMIT:usize=8192;
type H=[u8;32];
fn hash(b:&[u8])->H{Sha256::digest(b).into()}
fn n(b:&[u8])->u64{u64::from_be_bytes(b.try_into().unwrap())}
fn sig(k:&VerifyingKey,m:&[u8],s:&[u8])->bool{
 !k.is_weak()&&Signature::from_slice(s).is_ok_and(|s|k.verify_strict(m,&s).is_ok())
}
fn msg(d:&[u8],parts:&[&[u8]])->Vec<u8>{let mut v=d.to_vec();for p in parts{v.extend_from_slice(p)}v}
pub struct Context{pub constitution:H,pub ledger:H,pub observer:VerifyingKey,pub writer:VerifyingKey,pub witnesses:[VerifyingKey;3]}
impl Context{
 fn valid(&self)->bool{
 let keys=[self.observer,self.writer,self.witnesses[0],self.witnesses[1],self.witnesses[2]];
 self.constitution!=[0;32]&&self.ledger!=[0;32]&&keys.iter().enumerate().all(|(i,k)|!k.is_weak()&&!keys[..i].contains(k))
 }
}
/// Expected receipt body must come from independently validated observation.
pub fn receipt(c:&Context,r:&[u8],expected:&[u8;217])->bool{
 if !c.valid()||r.len()!=RECEIPT||&r[..217]!=expected||r[..32]!=c.constitution||r[160..192]==[0;32]||r[216]>6{return false}
 let prior=n(&r[192..200]);let observed=n(&r[200..208]);let tail=n(&r[208..216]);
 if prior.checked_add(tail)!=Some(observed)||observed>67108864||tail>11534778||(r[216]==0)!=(tail==0){return false}
 sig(&c.observer,&msg(b"QUARTZ/G267/IDENTIFIED-INTERRUPTION\0",&[&r[..217]]),&r[217..])
}
/// Replay requires expected observations, not just writer assertions.
pub fn replay(c:&Context,rows:&[u8],expected:&[[u8;217]])->Option<H>{
 if !c.valid()||rows.len()%ROW!=0||rows.len()/ROW>LIMIT||rows.len()/ROW!=expected.len(){return None}
 let mut head=[0;32];let mut seen=BTreeSet::new();
 for(i,r)in rows.chunks_exact(ROW).enumerate(){
 if n(&r[..8])!=i as u64||r[8..40]!=head||!receipt(c,&r[40..321],&expected[i])||!seen.insert(&expected[i][160..192])||
 !sig(&c.writer,&msg(b"QUARTZ/G268/ROW\0",&[&c.constitution,&c.ledger,&r[..321]]),&r[321..]){return None}
 head=hash(r);
 }Some(head)
}
/// Verify exact anchored prefix; caller must provide genuinely external pin.
pub fn checkpoint(c:&Context,cp:&[u8],pin:H,epoch:u64,previous:H,rows:&[u8],expected:&[[u8;217]])->bool{
 if !c.valid()||cp.len()!=CHECKPOINT||hash(cp)!=pin||cp[..32]!=c.constitution||cp[32..64]!=c.ledger||n(&cp[144..152])!=epoch||cp[112..144]!=previous||cp[152..184].iter().all(|b|*b==0){return false}
 // Layout: count 64..72, bytes 72..80, head 80..112, previous 112..144,
 // epoch 144..152, challenge 152..184.
 if (epoch==0)!=(previous==[0;32]){return false}
 let count=n(&cp[64..72]);let bytes=n(&cp[72..80]);
 if count>LIMIT as u64||count.checked_mul(ROW as u64)!=Some(bytes)||bytes!=rows.len() as u64{return false}
 if replay(c,rows,expected).is_none_or(|h|cp[80..112]!=h){return false}
 let m=msg(b"QUARTZ/G269/CHECKPOINT\0",&[&cp[..184]]);
 c.witnesses.iter().enumerate().all(|(i,k)|sig(k,&m,&cp[184+i*64..248+i*64]))
}

#[cfg(test)]
mod tests{
 use super::*;use ed25519_dalek::{SigningKey,Signer};
 fn fixture()->(Context,[SigningKey;5]){
 let k=[1,2,3,4,5].map(|n|SigningKey::from_bytes(&[n;32]));
 (Context{constitution:[6;32],ledger:[7;32],observer:k[0].verifying_key(),writer:k[1].verifying_key(),witnesses:[k[2].verifying_key(),k[3].verifying_key(),k[4].verifying_key()]},k)
 }
 #[test]fn empty_checkpoint(){
 let(c,k)=fixture();let mut b=vec![0;184];b[..32].copy_from_slice(&c.constitution);b[32..64].copy_from_slice(&c.ledger);b[152]=1;
 let m=msg(b"QUARTZ/G269/CHECKPOINT\0",&[&b]);for key in &k[2..]{b.extend(key.sign(&m).to_bytes())}
 assert!(checkpoint(&c,&b,hash(&b),0,[0;32],&[],&[]));
 let pin=hash(&b);b[200]^=1;assert!(!checkpoint(&c,&b,pin,0,[0;32],&[],&[]));assert!(!checkpoint(&c,&b,hash(&b),0,[0;32],&[],&[]));
 }
 #[test]fn receipt_row(){
 let(c,k)=fixture();let mut e=[1;217];e[..32].copy_from_slice(&c.constitution);e[192..216].fill(0);e[216]=0;
 let mut r=e.to_vec();r.extend(k[0].sign(&msg(b"QUARTZ/G267/IDENTIFIED-INTERRUPTION\0",&[&e])).to_bytes());
 assert!(receipt(&c,&r,&e));let mut row=vec![0;40];row.extend(r);
 row.extend(k[1].sign(&msg(b"QUARTZ/G268/ROW\0",&[&c.constitution,&c.ledger,&row])).to_bytes());
 assert_eq!(replay(&c,&row,&[e]),Some(hash(&row)));
 for cut in 1..ROW{assert!(replay(&c,&row[..cut],&[e]).is_none())}
 row[80]^=1;assert!(replay(&c,&row,&[e]).is_none());
 }
}
