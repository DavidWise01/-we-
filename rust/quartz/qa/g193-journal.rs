//! G193 fixed-record persistent journal candidate. .dlw
//! Single exclusive writer assumed; no authentication or power-loss guarantee.
use std::{fs::{File,OpenOptions},io::{self,Read,Write},path::Path};
const LIMIT:usize=128;
const WIDTH:usize=65;
type Digest=[u8;32];
#[derive(Debug,PartialEq,Eq)]
pub struct Recovery { pub head:Digest,pub committed:usize,pub pending:Option<Digest> }
fn invalid()->io::Error{io::Error::new(io::ErrorKind::InvalidData,"journal invalid or incomplete")}
pub fn recover(path:&Path,genesis:Digest)->io::Result<Recovery>{
    let mut bytes=Vec::new();
    File::open(path)?.take((2*LIMIT*WIDTH+1) as u64).read_to_end(&mut bytes)?;
    if genesis==[0;32] || bytes.len()>2*LIMIT*WIDTH || bytes.len()%WIDTH!=0{return Err(invalid())}
    let mut r=Recovery{head:genesis,committed:0,pending:None};
    for row in bytes.chunks_exact(WIDTH){
        let prev:Digest=row[1..33].try_into().map_err(|_|invalid())?;
        let next:Digest=row[33..65].try_into().map_err(|_|invalid())?;
        if prev!=r.head || next==prev || next==[0;32]{return Err(invalid())}
        match (row[0],r.pending){
            (1,None) if r.committed<LIMIT=>r.pending=Some(next),
            (2,Some(p)) if p==next=>{r.head=next;r.pending=None;r.committed+=1;},
            _=>return Err(invalid())
        }
    }
    Ok(r)
}
fn append(file:&mut File,kind:u8,prev:Digest,next:Digest)->io::Result<()>{
    let mut row=[0;WIDTH];row[0]=kind;row[1..33].copy_from_slice(&prev);row[33..].copy_from_slice(&next);
    file.write_all(&row)?;file.sync_all()
}
pub fn commit(path:&Path,genesis:Digest,expected:Digest,next:Digest)->io::Result<()>{
    let r=recover(path,genesis)?;
    if r.pending.is_some() || r.head!=expected || r.committed>=LIMIT || next==expected || next==[0;32]{return Err(invalid())}
    let mut f=OpenOptions::new().append(true).open(path)?;
    append(&mut f,1,expected,next)?;
    append(&mut f,2,expected,next)
}
#[cfg(test)]
mod tests{
 use super::*;
 fn fixture(name:&str)->std::path::PathBuf{
 let p=std::env::temp_dir().join(format!("quartz-g193-{}-{}",std::process::id(),name));
 File::create(&p).unwrap();p
 }
 #[test]fn roundtrip(){let p=fixture("roundtrip");commit(&p,[1;32],[1;32],[2;32]).unwrap();assert_eq!(recover(&p,[1;32]).unwrap().head,[2;32]);assert!(commit(&p,[1;32],[1;32],[3;32]).is_err());std::fs::remove_file(p).unwrap();}
 #[test]fn pending_hold(){let p=fixture("pending");append(&mut OpenOptions::new().append(true).open(&p).unwrap(),1,[1;32],[2;32]).unwrap();let r=recover(&p,[1;32]).unwrap();assert_eq!(r.head,[1;32]);assert_eq!(r.pending,Some([2;32]));assert!(commit(&p,[1;32],[1;32],[3;32]).is_err());std::fs::remove_file(p).unwrap();}
 #[test]fn torn_tail(){let p=fixture("torn");OpenOptions::new().append(true).open(&p).unwrap().write_all(&[1]).unwrap();assert!(recover(&p,[1;32]).is_err());std::fs::remove_file(p).unwrap();}
}
