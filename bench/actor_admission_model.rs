//! Source-free executable model. NOT an Atto compiler, runtime, or guest.
use std::collections::VecDeque;
const ACTORS: usize = 16;
const LIMIT: usize = 64;
const BODY_LIMIT: usize = 16_384;
const DEADLINE_MS: u64 = 5_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Ticket { slot: usize, generation: u64, actor: usize, epoch: u64 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Denied { Full, TooLarge, AllDown, Stale }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Done { Completed, Expired }
#[derive(Clone, Copy, Debug)]
struct Lease { actor: usize, epoch: u64, deadline: u64 }
#[derive(Clone, Copy, Debug)]
struct Slot { generation: u64, lease: Option<Lease> }
#[derive(Clone, Copy, Debug)]
struct Actor { epoch: u64, alive: bool, admitted: usize }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Control { Panic { actor: usize, epoch: u64, dropped: usize } }
struct Model {
    slots: [Slot; LIMIT],
    actors: [Actor; ACTORS],
    cursor: usize,
    control: VecDeque<Control>,
    normal: VecDeque<u64>,
}
impl Model {
    fn new() -> Self {
        Self {
            slots: [Slot { generation: 0, lease: None }; LIMIT],
            actors: [Actor { epoch: 1, alive: true, admitted: 0 }; ACTORS],
            cursor: 0, control: VecDeque::new(), normal: VecDeque::new(),
        }
    }
    fn active(&self) -> usize { self.slots.iter().filter(|s| s.lease.is_some()).count() }
    fn invariants(&self) {
        assert!(self.active() <= LIMIT);
        for (i, a) in self.actors.iter().enumerate() {
            let counted = self.slots.iter().filter(|s| {
                s.lease.is_some_and(|l| l.actor == i)
            }).count();
            assert_eq!(a.admitted, counted);
            if !a.alive { assert_eq!(counted, 0); }
        }
    }
    fn admit(&mut self, now: u64, bytes: usize) -> Result<Ticket, Denied> {
        if bytes > BODY_LIMIT { return Err(Denied::TooLarge); }
        let slot = self.slots.iter().position(|s| s.lease.is_none()).ok_or(Denied::Full)?;
        let actor = (0..ACTORS).map(|x| (self.cursor+x)%ACTORS)
            .find(|&i| self.actors[i].alive).ok_or(Denied::AllDown)?;
        let deadline = now.checked_add(DEADLINE_MS).ok_or(Denied::Stale)?;
        let generation = self.slots[slot].generation.checked_add(1).expect("generation rollover");
        let epoch = self.actors[actor].epoch;
        self.slots[slot] = Slot { generation, lease: Some(Lease{ actor, epoch, deadline }) };
        self.actors[actor].admitted += 1;
        self.cursor = (actor+1)%ACTORS;
        self.invariants();
        Ok(Ticket { slot, generation, actor, epoch })
    }
    fn validate(&self, t: Ticket) -> Result<Lease, Denied> {
        let s = self.slots.get(t.slot).ok_or(Denied::Stale)?;
        let l = s.lease.ok_or(Denied::Stale)?;
        let a = &self.actors[l.actor];
        if s.generation != t.generation || l.actor != t.actor || l.epoch != t.epoch
            || !a.alive || a.epoch != t.epoch { return Err(Denied::Stale); }
        Ok(l)
    }
    fn release(&mut self, t: Ticket) -> Result<(), Denied> {
        self.validate(t)?;
        self.slots[t.slot].lease = None;
        self.actors[t.actor].admitted -= 1;
        self.invariants();
        Ok(())
    }
    fn complete(&mut self, t: Ticket, now: u64) -> Result<Done, Denied> {
        let l = self.validate(t)?;
        self.release(t)?;
        Ok(if now > l.deadline { Done::Expired } else { Done::Completed })
    }
    fn cancel(&mut self, t: Ticket) -> Result<(), Denied> { self.release(t) }
    fn expire(&mut self, now: u64) -> usize {
        let expired: Vec<_> = self.slots.iter().enumerate().filter_map(|(slot,s)| {
            s.lease.filter(|l| now > l.deadline).map(|l| Ticket {
                slot, generation: s.generation, actor: l.actor, epoch: l.epoch
            })
        }).collect();
        for t in expired.iter().copied() { self.release(t).expect("expired live lease"); }
        expired.len()
    }
    fn panic_actor(&mut self, id: usize) -> Result<(), Denied> {
        let a = self.actors.get(id).ok_or(Denied::Stale)?;
        if !a.alive { return Err(Denied::AllDown); }
        let epoch = a.epoch;
        let mut dropped = 0;
        for s in &mut self.slots {
            if s.lease.is_some_and(|l| l.actor == id) {
                s.lease = None;
                dropped += 1;
            }
        }
        self.actors[id].admitted = 0;
        self.actors[id].alive = false;
        self.control.push_back(Control::Panic { actor: id, epoch, dropped });
        self.invariants();
        Ok(())
    }
    fn restart(&mut self, id: usize) -> Result<(), Denied> {
        let a = self.actors.get_mut(id).ok_or(Denied::Stale)?;
        if a.alive { return Err(Denied::Stale); }
        a.epoch = a.epoch.checked_add(1).expect("epoch rollover");
        a.alive = true;
        self.invariants();
        Ok(())
    }
    fn next_notice(&mut self) -> Option<&'static str> {
        if self.control.pop_front().is_some() { return Some("CONTROL"); }
        if self.normal.pop_front().is_some() { return Some("normal"); }
        None
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc,Mutex};
    use std::thread;
    #[test] fn exact_body_limit() {
        let mut m=Model::new();
        let t=m.admit(0,BODY_LIMIT).unwrap();
        assert_eq!(m.admit(0,BODY_LIMIT+1),Err(Denied::TooLarge));
        assert_eq!(m.complete(t,DEADLINE_MS),Ok(Done::Completed));
    }
    #[test] fn capacity_and_release() {
        let mut m=Model::new();
        let tickets:Vec<_>=(0..LIMIT).map(|_|m.admit(0,1).unwrap()).collect();
        assert_eq!(m.admit(0,1),Err(Denied::Full));
        for t in tickets {m.cancel(t).unwrap();}
        assert_eq!(m.active(),0);
    }
    #[test] fn multi_receive_and_pool_spread() {
        let mut m=Model::new();
        let tickets:Vec<_>=(0..32).map(|_|m.admit(0,1).unwrap()).collect();
        assert_eq!(tickets.iter().filter(|t|t.actor==0).count(),2);
        assert_eq!(m.actors[0].admitted,2);
    }
    #[test] fn duplicate_completion_rejected() {
        let mut m=Model::new();
        let t=m.admit(0,0).unwrap();
        assert_eq!(m.complete(t,0),Ok(Done::Completed));
        assert_eq!(m.complete(t,0),Err(Denied::Stale));
    }
    #[test] fn generation_prevents_aba() {
        let mut m=Model::new();
        let old=m.admit(0,0).unwrap();
        m.cancel(old).unwrap();
        let fresh=m.admit(0,0).unwrap();
        assert_eq!(old.slot,fresh.slot);
        assert_ne!(old.generation,fresh.generation);
        assert_eq!(m.cancel(old),Err(Denied::Stale));
        assert_eq!(m.complete(fresh,0),Ok(Done::Completed));
    }
    #[test] fn deadline_boundary_and_sweep() {
        let mut m=Model::new();
        let t=m.admit(20,0).unwrap();
        assert_eq!(m.expire(5020),0);
        assert_eq!(m.complete(t,5021),Ok(Done::Expired));
        let t=m.admit(0,0).unwrap();
        assert_eq!(m.expire(5001),1);
        assert_eq!(m.complete(t,5001),Err(Denied::Stale));
    }
    #[test] fn cancellation_is_single_use() {
        let mut m=Model::new();
        let t=m.admit(0,1).unwrap();
        m.cancel(t).unwrap();
        assert_eq!(m.active(),0);
        assert_eq!(m.cancel(t),Err(Denied::Stale));
    }
    #[test] fn panic_not_intercepted_other_actor_survives() {
        let mut m=Model::new();
        let a=m.admit(0,1).unwrap();
        let b=m.admit(0,1).unwrap();
        m.normal.push_back(1);
        m.panic_actor(a.actor).unwrap();
        assert_eq!(m.complete(a,1),Err(Denied::Stale));
        assert_eq!(m.complete(b,1),Ok(Done::Completed));
        assert_eq!(m.next_notice(),Some("CONTROL"));
        assert_eq!(m.next_notice(),Some("normal"));
        assert_eq!(m.panic_actor(a.actor),Err(Denied::AllDown));
    }
    #[test] fn restart_keeps_prior_epoch_invalid() {
        let mut m=Model::new();
        let t=m.admit(0,1).unwrap();
        m.panic_actor(t.actor).unwrap();
        m.restart(t.actor).unwrap();
        assert_eq!(m.complete(t,0),Err(Denied::Stale));
    }
    #[test] fn all_down_denies_until_restart() {
        let mut m=Model::new();
        for i in 0..ACTORS {m.panic_actor(i).unwrap();}
        assert_eq!(m.admit(0,1),Err(Denied::AllDown));
        m.restart(4).unwrap();
        assert_eq!(m.admit(0,1).unwrap().actor,4);
    }
    #[test] fn threaded_admit_release_preserves_invariants() {
        let m=Arc::new(Mutex::new(Model::new()));
        let tasks:Vec<_>=(0..12).map(|_| {
            let shared=Arc::clone(&m);
            thread::spawn(move||{
                for k in 0..100 {
                    let t=shared.lock().unwrap().admit(k,k as usize%10).unwrap();
                    assert_eq!(shared.lock().unwrap().complete(t,k),Ok(Done::Completed));
                }
            })
        }).collect();
        for t in tasks {t.join().unwrap();}
        let m=m.lock().unwrap();
        m.invariants();
        assert_eq!(m.active(),0);
    }
    #[test] fn control_notice_tracks_exact_dropped_leases() {
        let mut m=Model::new();
        for _ in 0..(ACTORS+1) {m.admit(0,1).unwrap();}
        m.panic_actor(0).unwrap();
        assert_eq!(m.control.front(),Some(&Control::Panic{actor:0,epoch:1,dropped:2}));
        assert_eq!(m.active(),ACTORS-1);
    }

    // Exercise every ordering of terminal operations on one admitted turn.
    // These are serialized model transitions, not a claim of backend execution.
    #[test]
    fn terminal_orderings_release_exactly_once_and_preserve_other_turn() {
        for first in 0..4 {
            for second in 0..4 {
                for third in 0..4 {
                    for fourth in 0..4 {
                        let order = [first, second, third, fourth];
                        let mut distinct = order;
                        distinct.sort_unstable();
                        if distinct != [0, 1, 2, 3] { continue; }
                        let mut m = Model::new();
                        let target = m.admit(0, 1).unwrap();
                        let other = m.admit(DEADLINE_MS + 1, 1).unwrap();
                        assert_ne!(target.actor, other.actor);
                        for (index, op) in order.into_iter().enumerate() {
                            let live = index == 0;
                            match op {
                                0 => assert_eq!(m.complete(target, DEADLINE_MS),
                                    if live { Ok(Done::Completed) } else { Err(Denied::Stale) }),
                                1 => assert_eq!(m.cancel(target),
                                    if live { Ok(()) } else { Err(Denied::Stale) }),
                                2 => assert_eq!(m.expire(DEADLINE_MS + 1), usize::from(live)),
                                3 => {
                                    m.panic_actor(target.actor).unwrap();
                                    assert_eq!(m.control.pop_front(), Some(Control::Panic {
                                        actor: target.actor, epoch: target.epoch,
                                        dropped: usize::from(live),
                                    }));
                                }
                                _ => unreachable!(),
                            }
                            assert_eq!(m.active(), 1);
                            assert_eq!(m.actors[target.actor].admitted, 0);
                            assert_eq!(m.actors[other.actor].admitted, 1);
                            m.invariants();
                        }
                        assert_eq!(m.complete(other, DEADLINE_MS + 1), Ok(Done::Completed));
                        m.restart(target.actor).unwrap();
                        assert_eq!(m.cancel(target), Err(Denied::Stale));
                        assert_eq!(m.active(), 0);
                        m.invariants();
                    }
                }
            }
        }
    }
}
