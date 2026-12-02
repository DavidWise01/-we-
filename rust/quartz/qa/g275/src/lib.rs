//! G275 signed synthetic fixtures through actual G266/G273 inspection. .dlw
use quartz_g266::*;
use quartz_g270::Context;
use quartz_g274::qualify;
use ed25519_dalek::{SigningKey,Signer};
use sha2::{Sha256,Digest};
fn h(b:&[u8])->[u8;32]{Sha256::digest(b).into()}
#[test]
fn signed_fracture_fixtures(){
 let k:[SigningKey;12]=std::array::from_fn(|i|SigningKey::from_bytes(&[(i+1)as u8;32]));
 let ja=k[4].verifying_key();let aa=k[5].verifying_key();
 let jp=JournalPin{records:0,digest:[0;32],signature:[0;64]};
 let ap=Anchor{receipts:0,digest:[0;32],signature:[0;64]};
 let t=Trust{witnesses:[k[0].verifying_key(),k[1].verifying_key(),k[2].verifying_key()],ledger:[31;32],genesis:[32;32],writer:k[3].verifying_key(),journal_authority:&ja,journal_pin:&jp,journal_minimum:0,archive_authority:&aa,archive_pin:&ap,archive_minimum:0};
 let at=ArchiveTrust{observer:k[6].verifying_key(),authority:k[7].verifying_key(),trust:&t,anchor:k[8].verifying_key(),custodian:k[9].verifying_key()};
 let c=[41;32];let ctx=Context{constitution:c,ledger:[42;32],observer:k[10].verifying_key(),writer:k[11].verifying_key(),witnesses:t.witnesses};
 let p=MixedArchiveIdentity{archive:[43;32],binding:[44;32],genesis:[45;32],succession_genesis:[46;32]};
 let id=assemble_mixed_identity(&at,c,&p,k[9].sign(&mixed_identity_message(c,&p).unwrap()).to_bytes()).unwrap();let ip=h(&id);
 let dir=std::env::temp_dir().join(format!("quartz-g275-{}",std::process::id()));std::fs::create_dir(&dir).unwrap();
 let path=dir.join("baseline");std::fs::write(&path,[]).unwrap();
 let zero=EvidenceHead{count:0,tip:[0;32]};
 let prior=inspect_identified_archive(&path,&at,c,&p,&id,ip,&zero).unwrap();
 let evidence=vec![0x5a;17];
 let a=InterruptionReceipt{binding:p.binding,witness:[47;32],candidate:[48;32],prior:AttemptHead{count:0,tip:[0;32]},report:ArchiveInterruptionReport{disposition:ArchiveInterruption::Conflicting,observed_bytes:17,observed_digest:h(&evidence),candidate_bytes:17}};
 let ar=assemble_interruption_receipt(&at,c,&a,k[6].sign(&interruption_signing_message(c,&a).unwrap()).to_bytes()).unwrap();
 let s=RawSuccessionReceipt{binding:p.binding,genesis:p.genesis,succession_genesis:p.succession_genesis,candidate:[49;32],prior:RawSuccessionHead{count:0,tip:[0;32]},report:RawSuccessionInterruptionReport{disposition:RawSuccessionInterruption::Conflicting,observed_bytes:17,observed_digest:h(&evidence),candidate_bytes:17}};
 let sr=assemble_succession_receipt(&at,c,&s,k[6].sign(&succession_receipt_signing_message(c,&s).unwrap()).to_bytes()).unwrap();
 let mut total=0;
 for (kind,inner) in [(EvidenceKind::ArchivedAttempt,ar),(EvidenceKind::Succession,sr)]{
 let m=identified_archive_signing_message(&at,c,&p,&id,ip,&zero,kind,&inner,&evidence).unwrap();let sig=k[6].sign(&m).to_bytes();
 let candidate=dir.join("candidate");std::fs::write(&candidate,[]).unwrap();
 retain_identified_archive(&candidate,&at,c,&p,&id,ip,&zero,kind,&inner,&evidence,sig).unwrap();
 let frame=std::fs::read(&candidate).unwrap();
 total+=qualify(&dir,&at,&ctx,&p,&id,ip,&prior,kind,&inner,&evidence,sig,&[],&frame,|m|k[10].sign(m).to_bytes()).unwrap();
 let mut corrupt=frame[..44].to_vec();corrupt[0]^=1;let control=dir.join("control");std::fs::write(&control,&corrupt).unwrap();
 let pp=quartz_g273::inventory_commitment(&prior);
 let (_,b)=quartz_g273::observe(&control,&at,&ctx,&p,&id,ip,&prior,pp,kind,&inner,&evidence,sig,h(&frame),[51;32],|m|k[10].sign(m).to_bytes()).unwrap();assert_eq!(b[216],6);
 assert!(quartz_g273::observe(&control,&at,&ctx,&p,&id,ip,&prior,pp,kind,&inner,&evidence,sig,[52;32],[53;32],|m|k[10].sign(m).to_bytes()).is_err());
 assert_eq!(std::fs::read(&control).unwrap(),corrupt);std::fs::remove_file(control).unwrap();std::fs::remove_file(candidate).unwrap();
 }
 assert_eq!(total,952);assert!(std::fs::read(path).unwrap().is_empty());std::fs::remove_dir_all(dir).unwrap();
}
