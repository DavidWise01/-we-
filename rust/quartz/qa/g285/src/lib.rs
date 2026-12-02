//! G285 persistent signed filesystem observation integration. Disposable common-custody fixtures. .dlw
#[cfg(test)]
mod tests{
use quartz_g270::{Context,ROW,CHECKPOINT};
use quartz_g282::{observe,verify,BODY};
use quartz_g284::{Store,Trust,message,ROW as RETENTION_ROW};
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
#[test]fn persist_all_observations(){
 let(c,k)=fixture();let observer=SigningKey::from_bytes(&[19;32]);let writer=SigningKey::from_bytes(&[20;32]);let key=observer.verifying_key();
 let t=Trust{constitution:c.constitution,source_ledger:c.ledger,retention_ledger:[21;32],observer:key,writer:writer.verifying_key()};
 let g=cp(&c,&k,0,[0;32],&[]);let(r,e)=row(&c,&k,0,[0;32]);let next:[u8;CHECKPOINT]=cp(&c,&k,1,h(&g),&r).try_into().unwrap();let pin=h(&next);
 let d=std::env::temp_dir().join(format!("g285-{}",std::process::id()));std::fs::create_dir(&d).unwrap();
 let b=d.join("rows");let l=d.join("retention");std::fs::write(&b,&r).unwrap();std::fs::write(&l,[]).unwrap();
 let mut tip=[0;32];let mut bodies:Vec<[u8;BODY]>=Vec::new();let mut counts=[0;7];
 // Each observed checkpoint fixture is isolated and retained unchanged until the test ends.
 for cut in 0..=CHECKPOINT+1{
 let a=d.join(format!("cp-{cut}"));let mut bytes=g.clone();
 if cut<=CHECKPOINT{bytes.extend(&next[..cut]);}else{bytes.extend(&next[..92]);bytes[g.len()]^=1;}
 std::fs::write(&a,&bytes).unwrap();
 let mut ch=[0;32];ch[..8].copy_from_slice(&((cut+1)as u64).to_be_bytes());
 let (receipt,body)=observe(&a,&b,&c,&key,&g,h(&g),&next,pin,&[e],ch,|m|observer.sign(m).to_bytes()).unwrap();
 let code=match cut{0=>0,1..=183=>1,184..=247=>2,248..=311=>3,312..=375=>4,376=>5,_=>6};
 assert_eq!(body[280],code);counts[code as usize]+=1;
 assert_eq!(body[160..192],h(&bytes));assert_eq!(body[192..224],h(&r));assert!(verify(&key,&receipt,&body));
 let mut store=Store::open(&l,&a,&t,&bodies,tip).unwrap();
 let mut row=(bodies.len()as u64).to_be_bytes().to_vec();row.extend(tip);row.extend(receipt);row.extend(writer.sign(&message(&t,&row)).to_bytes());
 let row:[u8;RETENTION_ROW]=row.try_into().unwrap();let prior=tip;tip=store.retain(&row,body,prior).unwrap();assert_eq!(tip,h(&row));bodies.push(body);
 assert!(store.retain(&row,body,prior).is_err());drop(store);
 assert_eq!(std::fs::read(&a).unwrap(),bytes);assert_eq!(std::fs::read(&b).unwrap(),r);
 }
 assert_eq!(counts,[1,183,64,64,64,1,1]);assert_eq!(bodies.len(),378);assert_eq!(std::fs::metadata(&l).unwrap().len(),169722);
 let last=d.join("cp-377");drop(Store::open(&l,&last,&t,&bodies,tip).unwrap());assert!(Store::open(&l,&last,&t,&[],[0;32]).is_err());
 let frozen=std::fs::read(&l).unwrap();assert_eq!(quartz_g284::replay(&t,&frozen,&bodies),Some(tip));
 for (i,body) in bodies.iter().enumerate(){let observed=std::fs::read(d.join(format!("cp-{i}"))).unwrap();assert_eq!(body[160..192],h(&observed));assert_eq!(body[192..224],h(&r));}
 assert_eq!(std::fs::read(&l).unwrap(),frozen);assert_eq!(std::fs::read(&b).unwrap(),r);std::fs::remove_dir_all(d).unwrap();
}
}
