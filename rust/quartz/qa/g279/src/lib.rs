//! G279 filesystem fracture qualification. Disposable common-custody fixtures. .dlw
#[cfg(test)]
mod tests{
use quartz_g270::{Context,ROW,CHECKPOINT};
use quartz_g277::{CHECKPOINT_BUDGET,CHECKPOINT_LIMIT};
use quartz_g278::Store;
use ed25519_dalek::{SigningKey,Signer};
use sha2::{Digest,Sha256};
type H=[u8;32];
fn h(b:&[u8])->H{Sha256::digest(b).into()}
fn fixture()->(Context,[SigningKey;5]){
 let k=[1,2,3,4,5].map(|n|SigningKey::from_bytes(&[n;32]));
 (Context{constitution:[6;32],ledger:[7;32],observer:k[0].verifying_key(),writer:k[1].verifying_key(),witnesses:[k[2].verifying_key(),k[3].verifying_key(),k[4].verifying_key()]},k)
}
fn cp(c:&Context,k:&[SigningKey;5],epoch:u64,prev:H,rows:&[u8])->Vec<u8>{
 let mut b=vec![0;184];b[..32].copy_from_slice(&c.constitution);b[32..64].copy_from_slice(&c.ledger);b[64..72].copy_from_slice(&((rows.len()/ROW)as u64).to_be_bytes());b[72..80].copy_from_slice(&(rows.len()as u64).to_be_bytes());
 if !rows.is_empty(){b[80..112].copy_from_slice(&h(&rows[rows.len()-ROW..]))}
 b[112..144].copy_from_slice(&prev);b[144..152].copy_from_slice(&epoch.to_be_bytes());b[152..160].copy_from_slice(&(epoch+1).to_be_bytes());
 let mut m=b"QUARTZ/G269/CHECKPOINT\0".to_vec();m.extend(&b);for key in &k[2..]{b.extend(key.sign(&m).to_bytes())}b
}
fn row(c:&Context,k:&[SigningKey;5],index:u64,prev:H)->(Vec<u8>,[u8;217]){
 let mut e=[1;217];e[..32].copy_from_slice(&c.constitution);e[160..168].copy_from_slice(&(index+1).to_be_bytes());e[192..216].fill(0);e[216]=0;
 let mut m=b"QUARTZ/G267/IDENTIFIED-INTERRUPTION\0".to_vec();m.extend(e);
 let mut r=index.to_be_bytes().to_vec();r.extend(prev);r.extend(e);r.extend(k[0].sign(&m).to_bytes());
 let mut m=b"QUARTZ/G268/ROW\0".to_vec();m.extend(c.constitution);m.extend(c.ledger);m.extend(&r);r.extend(k[1].sign(&m).to_bytes());(r,e)
}
#[test]fn every_checkpoint_fracture(){
 let(c,k)=fixture();let g=cp(&c,&k,0,[0;32],&[]);let(r,e)=row(&c,&k,0,[0;32]);let next=cp(&c,&k,1,h(&g),&r);let pin=h(&next);
 let d=std::env::temp_dir().join(format!("g279-fracture-{}",std::process::id()));std::fs::create_dir(&d).unwrap();let a=d.join("cp");let b=d.join("rows");std::fs::write(&b,&r).unwrap();
 for cut in 1..CHECKPOINT{
 let mut fractured=g.clone();fractured.extend(&next[..cut]);std::fs::write(&a,&fractured).unwrap();
 assert!(Store::open(&a,&b,&c,pin,&[e]).is_err());assert_eq!(std::fs::read(&a).unwrap(),fractured);
 }
 let mut full=g;full.extend(next);std::fs::write(&a,&full).unwrap();drop(Store::open(&a,&b,&c,pin,&[e]).unwrap());assert_eq!(std::fs::read(&b).unwrap(),r);
 std::fs::remove_dir_all(d).unwrap();
}
#[test]fn exact_capacity(){
 let(c,k)=fixture();let mut rows=Vec::new();let mut expected=Vec::new();let mut history=cp(&c,&k,0,[0;32],&[]);let mut tip=h(&history);let mut head=[0;32];
 for epoch in 1..CHECKPOINT_LIMIT{
 let(r,e)=row(&c,&k,(epoch-1)as u64,head);head=h(&r);rows.extend(r);expected.push(e);
 let next=cp(&c,&k,epoch as u64,tip,&rows);tip=h(&next);history.extend(next);
 }
 assert_eq!(history.len(),CHECKPOINT_BUDGET);
 let d=std::env::temp_dir().join(format!("g279-capacity-{}",std::process::id()));std::fs::create_dir(&d).unwrap();let a=d.join("cp");let b=d.join("rows");std::fs::write(&a,&history).unwrap();std::fs::write(&b,&rows).unwrap();
 let mut store=Store::open(&a,&b,&c,tip,&expected).unwrap();
 let(r,e)=row(&c,&k,(CHECKPOINT_LIMIT-1)as u64,head);rows.extend(r);expected.push(e);std::fs::write(&b,&rows).unwrap();
 let next:[u8;CHECKPOINT]=cp(&c,&k,CHECKPOINT_LIMIT as u64,tip,&rows).try_into().unwrap();assert!(store.append(&next,&expected,tip).is_err());drop(store);assert_eq!(std::fs::read(&a).unwrap(),history);
 std::fs::remove_dir_all(d).unwrap();
}
}
