//! G191 isolated process-local CAS candidate. .dlw
//! No durable persistence or cryptographic authentication claim.
#[path = "g190-atomic.rs"]
mod atomic;
use atomic::{Digest, State, Error};
use std::collections::BTreeMap;
use std::sync::Mutex;
#[derive(Debug, PartialEq, Eq)]
pub enum Reject { Busy, Stale, Invalid(Error), Full }
pub struct Gate { inner: Mutex<(u64, State, Vec<State>)> }
impl Gate {
    pub fn new(state: State) -> Self { Self { inner: Mutex::new((0,state,Vec::new())) } }
    pub fn snapshot(&self) -> Result<(u64,State),Reject> {
        let g=self.inner.lock().map_err(|_|Reject::Busy)?;
        Ok((g.0,g.1.clone()))
    }
    pub fn transact(&self, revision:u64, root:Digest, challenge:Digest, consume:bool,
        digest:impl FnOnce(u64,Digest,&BTreeMap<Digest,bool>)->Digest)
        -> Result<u64,Reject> {
        let mut g=self.inner.lock().map_err(|_|Reject::Busy)?;
        if revision!=g.0 { return Err(Reject::Stale); }
        if g.2.len()>=128 { return Err(Reject::Full); }
        let next_rev=g.0.checked_add(1).ok_or(Reject::Full)?;
        let next=g.1.prepare(root,challenge,consume,digest).map_err(Reject::Invalid)?;
        let old=std::mem::replace(&mut g.1,next);
        g.2.push(old);
        g.0=next_rev;
        Ok(next_rev)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn d(n:u8)->Digest{[n;32]}
    #[test] fn stale_writer() {
        let g=Gate::new(State::new(d(1)).unwrap());
        assert_eq!(g.transact(0,d(1),d(9),false,|_,_,_|d(2)),Ok(1));
        let before=g.snapshot().unwrap();
        assert_eq!(g.transact(0,d(1),d(8),false,|_,_,_|d(3)),Err(Reject::Stale));
        assert_eq!(g.snapshot().unwrap(),before);
    }
    #[test] fn rejected_mutation() {
        let g=Gate::new(State::new(d(1)).unwrap());
        let before=g.snapshot().unwrap();
        assert_eq!(g.transact(0,d(1),d(9),true,|_,_,_|d(2)),Err(Reject::Invalid(Error::Unknown)));
        assert_eq!(g.snapshot().unwrap(),before);
    }
    #[test] fn concurrent_writers() {
        let g=Gate::new(State::new(d(1)).unwrap());
        std::thread::scope(|s| {
            let a=s.spawn(||g.transact(0,d(1),d(9),false,|_,_,_|d(2)));
            let b=s.spawn(||g.transact(0,d(1),d(8),false,|_,_,_|d(3)));
            let results=[a.join().unwrap(),b.join().unwrap()];
            assert_eq!(results.iter().filter(|r|r.is_ok()).count(),1);
            assert_eq!(results.iter().filter(|r|**r==Err(Reject::Stale)).count(),1);
        });
    }
}
