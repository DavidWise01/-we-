//! G276 nonempty ancestry and persistent signed observations. .dlw
use quartz_g266::*;
use quartz_g270::Context;
use quartz_g271::Retention;
use quartz_g273::{observe,inventory_commitment};
use ed25519_dalek::{SigningKey,Signer};
use sha2::{Sha256,Digest};
fn h(b:&[u8])->[u8;32]{Sha256::digest(b).into()}
#[test]
fn nonempty_persistent_observations(){
 let k:[SigningKey;12]=std::array::from_fn(|i|SigningKey::from_bytes(&[(i+1)as u8;32]));
 let ja=k[4].verifying_key();let aa=k[5].verifying_key();
 let jp=JournalPin{records:0,digest:[0;32],signature:[0;64]};
 let ap=Anchor{receipts:0,digest:[0;32],signature:[0;64]};
 let t=Trust{witnesses:[k[0].verifying_key(),k[1].verifying_key(),k[2].verifying_key()],ledger:[31;32],genesis:[32;32],writer:k[3].verifying_key(),journal_authority:&ja,journal_pin:&jp,journal_minimum:0,archive_authority:&aa,archive_pin:&ap,archive_minimum:0};
 let at=ArchiveTrust{observer:k[6].verifying_key(),authority:k[7].verifying_key(),trust:&t,anchor:k[8].verifying_key(),custodian:k[9].verifying_key()};
 let c=[41;32];let ctx=Context{constitution:c,ledger:[42;32],observer:k[10].verifying_key(),writer:k[11].verifying_key(),witnesses:t.witnesses};
 let p=MixedArchiveIdentity{archive:[43;32],binding:[44;32],genesis:[45;32],succession_genesis:[46;32]};
 let id=assemble_mixed_identity(&at,c,&p,k[9].sign(&mixed_identity_message(c,&p).unwrap()).to_bytes()).unwrap();let ip=h(&id);
 let dir=std::env::temp_dir().join(format!("quartz-g276-{}",std::process::id()));std::fs::create_dir(&dir).unwrap();
 let path=dir.join("baseline");std::fs::write(&path,[]).unwrap();
 let zero=EvidenceHead{count:0,tip:[0;32]};
 let evidence=vec![0x5a;17];
 let a=InterruptionReceipt{binding:p.binding,witness:[47;32],candidate:[48;32],prior:AttemptHead{count:0,tip:[0;32]},report:ArchiveInterruptionReport{disposition:ArchiveInterruption::Conflicting,observed_bytes:17,observed_digest:h(&evidence),candidate_bytes:17}};
 let ar=assemble_interruption_receipt(&at,c,&a,k[6].sign(&interruption_signing_message(c,&a).unwrap()).to_bytes()).unwrap();
 let s=RawSuccessionReceipt{binding:p.binding,genesis:p.genesis,succession_genesis:p.succession_genesis,candidate:[49;32],prior:RawSuccessionHead{count:0,tip:[0;32]},report:RawSuccessionInterruptionReport{disposition:RawSuccessionInterruption::Conflicting,observed_bytes:17,observed_digest:h(&evidence),candidate_bytes:17}};
 let sr=assemble_succession_receipt(&at,c,&s,k[6].sign(&succession_receipt_signing_message(c,&s).unwrap()).to_bytes()).unwrap();
 let m=identified_archive_signing_message(&at,c,&p,&id,ip,&zero,EvidenceKind::ArchivedAttempt,&ar,&evidence).unwrap();
 let head=retain_identified_archive(&path,&at,c,&p,&id,ip,&zero,EvidenceKind::ArchivedAttempt,&ar,&evidence,k[6].sign(&m).to_bytes()).unwrap();
 let prior=inspect_identified_archive(&path,&at,c,&p,&id,ip,&head).unwrap();
 let baseline=std::fs::read(&path).unwrap();assert_eq!(prior.head.count,1);
 let ledger=dir.join("retention");std::fs::write(&ledger,[]).unwrap();
 let mut g=Retention::open(&ledger,&path,&ctx,&[],[0;32]).unwrap();
 let mut tip=[0;32];let mut bodies=Vec::new();
 for (kind,inner) in [(EvidenceKind::ArchivedAttempt,ar),(EvidenceKind::Succession,sr)]{
 let m=identified_archive_signing_message(&at,c,&p,&id,ip,&head,kind,&inner,&evidence).unwrap();let sig=k[6].sign(&m).to_bytes();
 let candidate=dir.join("candidate");std::fs::write(&candidate,&baseline).unwrap();
 retain_identified_archive(&candidate,&at,c,&p,&id,ip,&head,kind,&inner,&evidence,sig).unwrap();
 let complete=std::fs::read(&candidate).unwrap();let frame=&complete[baseline.len()..];
 let cuts=[0,1,89,89+inner.len(),frame.len()-64,frame.len()];
 for (cut,code) in cuts.into_iter().zip([0,1,2,3,4,5]){
 let mut bytes=baseline.clone();bytes.extend(&frame[..cut]);let fixture=dir.join("fixture");
 std::fs::write(&fixture,&bytes).unwrap();
 let mut challenge=[0;32];challenge[..8].copy_from_slice(&((bodies.len()+1)as u64).to_be_bytes());
 let (r,b)=observe(&fixture,&at,&ctx,&p,&id,ip,&prior,inventory_commitment(&prior),kind,&inner,&evidence,sig,h(frame),challenge,|m|k[10].sign(m).to_bytes()).unwrap();
 assert_eq!(b[216],code);assert_eq!(std::fs::read(&fixture).unwrap(),bytes);
 let mut row=(bodies.len()as u64).to_be_bytes().to_vec();row.extend(tip);row.extend(r);
 let mut m=b"QUARTZ/G268/ROW\0".to_vec();m.extend(ctx.constitution);m.extend(ctx.ledger);m.extend(&row);row.extend(k[11].sign(&m).to_bytes());
 tip=g.retain(&row.try_into().unwrap(),b).unwrap();bodies.push(b);
 std::fs::remove_file(fixture).unwrap();
 }
 std::fs::remove_file(candidate).unwrap();
 }
 drop(g);assert_eq!(bodies.len(),12);assert_eq!(std::fs::metadata(&ledger).unwrap().len(),4620);
 drop(Retention::open(&ledger,&path,&ctx,&bodies,tip).unwrap());
 assert!(Retention::open(&ledger,&path,&ctx,&[],[0;32]).is_err());
 assert_eq!(std::fs::read(&path).unwrap(),baseline);
 std::fs::remove_dir_all(dir).unwrap();
}
