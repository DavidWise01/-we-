//! G190 candidate atomic admission model. .dlw
//! In-memory only; caller must authenticate and durably CAS the entire state.
use std::collections::BTreeMap;
pub type Digest = [u8; 32];
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct State { generation: u64, root: Digest, challenges: BTreeMap<Digest, bool> }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error { Stale, Replay, Unknown, Capacity, Overflow, Commitment }
impl State {
    pub fn new(root: Digest) -> Result<Self, Error> {
        if root == [0;32] { return Err(Error::Commitment); }
        Ok(Self { generation: 0, root, challenges: BTreeMap::new() })
    }
    pub fn prepare(&self, expected: Digest, challenge: Digest, consume: bool,
        commitment: impl FnOnce(u64, Digest, &BTreeMap<Digest,bool>) -> Digest)
        -> Result<Self, Error> {
        if expected != self.root { return Err(Error::Stale); }
        if challenge == [0;32] { return Err(Error::Unknown); }
        let mut next = self.clone();
        match (consume, next.challenges.get(&challenge)) {
            (true, Some(false)) => { next.challenges.insert(challenge,true); }
            (true, None) => return Err(Error::Unknown),
            (_, Some(_)) => return Err(Error::Replay),
            (false, None) => {
                if next.challenges.len() >= 8192 { return Err(Error::Capacity); }
                next.challenges.insert(challenge,false);
            }
        }
        next.generation = self.generation.checked_add(1).ok_or(Error::Overflow)?;
        next.root = commitment(next.generation,self.root,&next.challenges);
        if next.root == self.root || next.root == [0;32] { return Err(Error::Commitment); }
        Ok(next)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn d(n:u8)->Digest { [n;32] }
    #[test] fn lifecycle() {
        let a=State::new(d(1)).unwrap();
        let b=a.prepare(d(1),d(9),false,|_,_,_|d(2)).unwrap();
        assert!(a.challenges.is_empty());
        assert_eq!(b.prepare(d(1),d(9),true,|_,_,_|d(3)),Err(Error::Stale));
        assert_eq!(b.prepare(d(2),d(9),false,|_,_,_|d(3)),Err(Error::Replay));
        let c=b.prepare(d(2),d(9),true,|_,_,_|d(3)).unwrap();
        assert_eq!(c.prepare(d(3),d(9),true,|_,_,_|d(4)),Err(Error::Replay));
        assert_eq!(b.challenges.get(&d(9)),Some(&false));
    }
    #[test] fn rejects_missing_or_unchanged() {
        let a=State::new(d(1)).unwrap();
        assert_eq!(a.prepare(d(1),d(9),true,|_,_,_|d(2)),Err(Error::Unknown));
        assert_eq!(a.prepare(d(1),d(9),false,|_,_,_|d(1)),Err(Error::Commitment));
    }
}
