//! G430 unified twenty-first-family persistent qualification. .dlw
#[cfg(test)]
mod tests{
use quartz_g420::{Trust,ROW,message};
use quartz_g418::BODY;
use quartz_g427::{observe,verify,RECEIPT,BODY as TWENTY_FIRST_BODY};
use quartz_g429::{Store,Trust as RetentionTrust,ROW as RETENTION_ROW};
use sha2::{Digest,Sha256};
use ed25519_dalek::{SigningKey,Signer};
type H=[u8;32];
fn h(b:&[u8])->H{Sha256::digest(b).into()}
#[test]fn persistent_filesystem_corpus(){
 let o=SigningKey::from_bytes(&[1;32]);let w=SigningKey::from_bytes(&[2;32]);
 let t=Trust{constitution:[3;32],source_ledger:[4;32],retention_ledger:[5;32],observer:o.verifying_key(),writer:w.verifying_key()};
 let make=|i:u64,prior:H|->([u8;ROW],[u8;BODY]){
 let mut b=[1;BODY];b[..32].copy_from_slice(&t.constitution);b[32..64].copy_from_slice(&t.source_ledger);b[192..200].copy_from_slice(&(i+1).to_be_bytes());b[224..232].copy_from_slice(&417u64.to_be_bytes());b[232..240].copy_from_slice(&417u64.to_be_bytes());b[240..248].fill(0);b[248]=0;
 let mut m=b"QUARTZ/G418/RETENTION-INTERRUPTION\0".to_vec();m.extend(b);let mut r=i.to_be_bytes().to_vec();r.extend(prior);r.extend(b);r.extend(o.sign(&m).to_bytes());r.extend(w.sign(&message(&t,&r)).to_bytes());(r.try_into().unwrap(),b)
 };
 let(a,b)=make(0,[0;32]);let(c,e)=make(1,h(&a));let pin=h(&c);
 let observer=SigningKey::from_bytes(&[19;32]);let key=observer.verifying_key();
 let d=std::env::temp_dir().join(format!("g430-{}",std::process::id()));std::fs::create_dir(&d).unwrap();
 let writer=SigningKey::from_bytes(&[20;32]);
 let rt=RetentionTrust{constitution:t.constitution,source_ledger:t.retention_ledger,retention_ledger:[21;32],observer:key,writer:writer.verifying_key()};
 let ledger=d.join("retention");std::fs::write(&ledger,[]).unwrap();
 let mut tip=[0;32];let mut bodies:Vec<[u8;TWENTY_FIRST_BODY]>=Vec::new();
 let mut corpus=Vec::new();let mut counts=[0;7];
 for n in 0..=ROW+1{
 let p=d.join(format!("archive-{n}"));let mut raw=a.to_vec();
 if n<=ROW{raw.extend(&c[..n]);}else{raw.extend(&c[..100]);raw[ROW]^=1;}
 std::fs::write(&p,&raw).unwrap();let mut ch=[0;32];ch[..8].copy_from_slice(&((n+1)as u64).to_be_bytes());
 let(receipt,body)=observe(&p,&t,&key,&a,&[b],h(&a),&c,&e,pin,ch,|m|observer.sign(m).to_bytes()).unwrap();
 let code=match n{0=>0,1..=7=>1,8..=39=>2,40..=352=>3,353..=416=>4,417=>5,_=>6};
 assert_eq!(body[248],code);counts[code as usize]+=1;
 assert_eq!(body[..32],t.constitution);assert_eq!(body[32..64],t.retention_ledger);assert_eq!(body[64..96],h(&a));assert_eq!(body[96..128],h(&a));assert_eq!(body[128..160],pin);assert_eq!(body[160..192],h(&raw));assert_eq!(body[192..224],ch);
 assert_eq!(body[224..232],(ROW as u64).to_be_bytes());assert_eq!(body[232..240],(raw.len()as u64).to_be_bytes());assert_eq!(body[240..248],((raw.len()-ROW)as u64).to_be_bytes());
 assert!(verify(&key,&receipt,&body));assert_eq!(std::fs::read(&p).unwrap(),raw);corpus.extend(receipt);
 let mut store=Store::open(&ledger,&p,&rt,&bodies,tip).unwrap();
 let mut row=(n as u64).to_be_bytes().to_vec();row.extend(tip);row.extend(receipt);row.extend(writer.sign(&quartz_g429::message(&rt,&row)).to_bytes());
 let row:[u8;RETENTION_ROW]=row.try_into().unwrap();let prior=tip;tip=store.retain(&row,body,prior).unwrap();assert_eq!(tip,h(&row));bodies.push(body);
 assert!(store.retain(&row,body,prior).is_err());
 drop(store);assert_eq!(std::fs::read(&p).unwrap(),raw);
 
 }
 assert_eq!(counts,[1,7,32,313,64,1,1]);assert_eq!(corpus.len(),419*RECEIPT);assert_eq!(corpus.len(),131147);
 for(i,r)in corpus.chunks_exact(RECEIPT).enumerate(){let raw=std::fs::read(d.join(format!("archive-{i}"))).unwrap();assert_eq!(r[160..192],h(&raw));}
 let p=d.join("archive-418");
 drop(Store::open(&ledger,&p,&rt,&bodies,tip).unwrap());
 assert!(Store::open(&ledger,&p,&rt,&[],[0;32]).is_err());
 let frozen=std::fs::read(&ledger).unwrap();assert_eq!(frozen.len(),174723);assert_eq!(bodies.len(),419);
 assert_eq!(quartz_g429::replay(&rt,&frozen,&bodies),Some(tip));
 for(i,row)in frozen.chunks_exact(RETENTION_ROW).enumerate(){let raw=std::fs::read(d.join(format!("archive-{i}"))).unwrap();assert_eq!(row[40+160..40+192],h(&raw));assert_eq!(&row[40..40+RECEIPT],&corpus[i*RECEIPT..(i+1)*RECEIPT]);}
 let original=std::fs::read(&p).unwrap();
 assert!(observe(&p,&t,&key,&a,&[b],[9;32],&c,&e,pin,[8;32],|m|observer.sign(m).to_bytes()).is_err());
 assert!(observe(&p,&t,&key,&a,&[b],h(&a),&c,&e,[9;32],[8;32],|m|observer.sign(m).to_bytes()).is_err());
 assert!(observe(&p,&t,&t.writer,&a,&[b],h(&a),&c,&e,pin,[8;32],|m|w.sign(m).to_bytes()).is_err());
 assert!(observe(&p,&t,&key,&a,&[],h(&a),&c,&e,pin,[8;32],|m|observer.sign(m).to_bytes()).is_err());
 assert!(observe(&p,&t,&key,&a,&[b],h(&a),&c,&e,pin,[0;32],|m|observer.sign(m).to_bytes()).is_err());
 assert!(observe(&p,&t,&key,&a,&[b],h(&a),&c,&e,pin,[8;32],|m|w.sign(m).to_bytes()).is_err());
 assert_eq!(std::fs::read(&p).unwrap(),original);
 let mut corrupt=original;corrupt[0]^=1;let q=d.join("corrupt");std::fs::write(&q,&corrupt).unwrap();
 assert!(observe(&q,&t,&key,&a,&[b],h(&a),&c,&e,pin,[8;32],|m|observer.sign(m).to_bytes()).is_err());assert_eq!(std::fs::read(&q).unwrap(),corrupt);
 assert_eq!(std::fs::read(&ledger).unwrap(),frozen);
 std::fs::remove_dir_all(d).unwrap();
}
}
