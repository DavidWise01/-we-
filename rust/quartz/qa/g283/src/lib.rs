//! G283 signed filesystem fracture qualification. Disposable common-custody fixtures. .dlw
#[cfg(test)]
mod tests{
use quartz_g270::{Context,ROW,CHECKPOINT};
use quartz_g282::{observe,verify,RECEIPT};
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
#[test]fn all_signed_prefixes(){
 let(c,k)=fixture();let observer=SigningKey::from_bytes(&[19;32]);let key=observer.verifying_key();
 let g=cp(&c,&k,0,[0;32],&[]);let(r,e)=row(&c,&k,0,[0;32]);let next:[u8;CHECKPOINT]=cp(&c,&k,1,h(&g),&r).try_into().unwrap();let pin=h(&next);
 let d=std::env::temp_dir().join(format!("g283-{}",std::process::id()));std::fs::create_dir(&d).unwrap();let a=d.join("cp");let b=d.join("rows");std::fs::write(&b,&r).unwrap();
 let mut counts=[0;7];let mut receipts=Vec::new();
 for cut in 0..=CHECKPOINT{
 let mut bytes=g.clone();bytes.extend(&next[..cut]);std::fs::write(&a,&bytes).unwrap();
 let mut ch=[0;32];ch[..8].copy_from_slice(&((cut+1)as u64).to_be_bytes());
 let (receipt,body)=observe(&a,&b,&c,&key,&g,h(&g),&next,pin,&[e],ch,|m|observer.sign(m).to_bytes()).unwrap();
 let code=match cut{0=>0,1..=183=>1,184..=247=>2,248..=311=>3,312..=375=>4,_=>5};
 assert_eq!(body[280],code);counts[code as usize]+=1;
 assert_eq!(body[160..192],h(&bytes));assert_eq!(body[192..224],h(&r));assert_eq!(body[272..280],(cut as u64).to_be_bytes());
 assert!(verify(&key,&receipt,&body));assert_eq!(std::fs::read(&a).unwrap(),bytes);assert_eq!(std::fs::read(&b).unwrap(),r);
 receipts.extend(receipt);
 }
 assert_eq!(counts,[1,183,64,64,64,1,0]);assert_eq!(receipts.len(),377*RECEIPT);
 let mut conflict=g.clone();conflict.extend(&next[..92]);conflict[g.len()]^=1;std::fs::write(&a,&conflict).unwrap();
 let (receipt,body)=observe(&a,&b,&c,&key,&g,h(&g),&next,pin,&[e],[91;32],|m|observer.sign(m).to_bytes()).unwrap();assert_eq!(body[280],6);assert!(verify(&key,&receipt,&body));
 assert!(observe(&a,&b,&c,&key,&g,h(&g),&next,[92;32],&[e],[93;32],|m|observer.sign(m).to_bytes()).is_err());
 assert!(observe(&a,&b,&c,&c.writer,&g,h(&g),&next,pin,&[e],[94;32],|m|k[1].sign(m).to_bytes()).is_err());
 assert!(observe(&a,&b,&c,&key,&g,h(&g),&next,pin,&[],[95;32],|m|observer.sign(m).to_bytes()).is_err());
 assert!(observe(&a,&b,&c,&key,&g,[96;32],&next,pin,&[e],[97;32],|m|observer.sign(m).to_bytes()).is_err());
 let mut bad_prior=conflict.clone();bad_prior[0]^=1;std::fs::write(&a,&bad_prior).unwrap();
 assert!(observe(&a,&b,&c,&key,&g,h(&g),&next,pin,&[e],[98;32],|m|observer.sign(m).to_bytes()).is_err());assert_eq!(std::fs::read(&a).unwrap(),bad_prior);
 std::fs::remove_dir_all(d).unwrap();
}
}
