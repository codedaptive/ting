use std::sync::{Condvar, Mutex, PoisonError};
use std::thread::ThreadId;

const FIXTURES: usize = 4;

pub(crate) struct Slots {
    state: Mutex<State>,
    freed: Condvar,
    bound: usize,
}

struct State {
    holders: Vec<(ThreadId, usize)>,
    waiting: usize,
}

impl Slots {
    pub(crate) const fn new(bound: usize) -> Slots {
        Slots {
            state: Mutex::new(State {
                holders: Vec::new(),
                waiting: 0,
            }),
            freed: Condvar::new(),
            bound,
        }
    }

    pub(crate) fn hold(&self) -> FixtureSlot<'_> {
        let thread = std::thread::current().id();
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((_, count)) = state.holders.iter_mut().find(|(id, _)| *id == thread) {
            *count += 1;
            return FixtureSlot { slots: self, thread };
        }
        state.waiting += 1;
        while state.holders.len() >= self.bound {
            state = self
                .freed
                .wait(state)
                .unwrap_or_else(PoisonError::into_inner);
        }
        state.waiting -= 1;
        state.holders.push((thread, 1));
        FixtureSlot { slots: self, thread }
    }

    pub(crate) fn waiting(&self) -> usize {
        self.state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .waiting
    }
}

pub(crate) struct FixtureSlot<'a> {
    slots: &'a Slots,
    thread: ThreadId,
}

impl Drop for FixtureSlot<'_> {
    fn drop(&mut self) {
        let mut state = self
            .slots
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let position = state
            .holders
            .iter()
            .position(|(thread, _)| *thread == self.thread)
            .unwrap();
        state.holders[position].1 -= 1;
        if state.holders[position].1 == 0 {
            state.holders.remove(position);
            self.slots.freed.notify_all();
        }
    }
}

static FIXTURE_SLOTS: Slots = Slots::new(FIXTURES);

pub(crate) fn fixture_slot() -> FixtureSlot<'static> {
    FIXTURE_SLOTS.hold()
}

thread_local! {
    static TEST_HOLD: std::cell::RefCell<Option<FixtureSlot<'static>>> =
        const { std::cell::RefCell::new(None) };
}

pub(crate) fn hold_for_test() {
    TEST_HOLD.with(|held| {
        let mut held = held.borrow_mut();
        if held.is_none() {
            *held = Some(fixture_slot());
        }
    });
}
