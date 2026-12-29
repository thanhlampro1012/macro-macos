use super::*;
use crate::gestures::{Action, Gestures, Trigger};
use std::time::Instant;

#[derive(Default)]
pub(super) struct Keyboard {
    pub gestures: Gestures,
    pub hyper_bindings: Vec<(u32, u32)>,
    modifier: Id,
    temporary: Vec<Id>,
    started: Option<Instant>,
}
impl Keyboard {
    pub unsafe fn prepare(&mut self) -> bool {
        // HID maps Caps Lock to F18. Reserve F18 before applying that change.
        if self.modifier.is_null() {
            let mut key = NIL;
            if RegisterEventHotKey(
                79,
                0,
                Pair(SIGNATURE, 0),
                GetEventDispatcherTarget(),
                0,
                &mut key,
            ) != 0
            {
                return false;
            }
            self.modifier = key;
        }
        true
    }

    unsafe fn release(&mut self) {
        self.started = None;
        for key in self.temporary.drain(..) {
            UnregisterEventHotKey(key);
        }
    }

    pub unsafe fn drop_modifier(&mut self) {
        if !self.modifier.is_null() {
            UnregisterEventHotKey(self.modifier);
            self.modifier = NIL;
        }
    }
    pub unsafe fn reset(&mut self, keep_modifier: bool) {
        self.release();
        if !keep_modifier {
            self.drop_modifier();
        }
        self.hyper_bindings.clear();
        self.gestures = Gestures::default();
    }
    unsafe fn modifier_event(&mut self, down: bool, now: Instant) -> bool {
        if !down {
            self.release();
            return true;
        }
        if self.started.is_some() || self.modifier.is_null() {
            return true;
        }
        self.started = Some(now);
        // Limit registrations to explicitly configured keys during a Caps Lock hold.
        for &(id, code) in &self.hyper_bindings {
            let mut key = NIL;
            if RegisterEventHotKey(
                code,
                0,
                Pair(SIGNATURE, id),
                GetEventDispatcherTarget(),
                0,
                &mut key,
            ) == 0
            {
                self.temporary.push(key);
            }
        }
        schedule(0, now, 5000); // Also release if a keyboard disconnects before key-up.
        self.temporary.len() == self.hyper_bindings.len()
    }
}

fn schedule(id: u32, instant: Instant, delay_ms: i64) {
    let token = Box::into_raw(Box::new((id, instant))).cast();
    unsafe {
        dispatch_after_f(
            dispatch_time(0, delay_ms * 1_000_000),
            addr_of!(_dispatch_main_q),
            token,
            timeout,
        );
    }
}
extern "C" fn timeout(ptr: Id) {
    let (id, when) = *unsafe { Box::from_raw(ptr.cast::<(u32, Instant)>()) };
    let fire = APP.with_borrow_mut(|s| {
        if id == 0 && s.keyboard.started == Some(when) {
            unsafe {
                s.keyboard.release();
            }
        }
        id != 0 && s.keyboard.gestures.still_held(id, when)
    });
    if fire {
        run(id);
    }
}
fn run(id: u32) {
    if let Some(steps) = APP.with_borrow(|s| s.tasks.get(&id).cloned()) {
        execute(id, steps);
    }
}
pub(super) fn handle(id: u32, down: bool) {
    let now = Instant::now();
    if id == 0 {
        if !APP.with_borrow_mut(|s| unsafe { s.keyboard.modifier_event(down, now) }) {
            send("notice", "Một phím Hyper đang được ứng dụng khác dùng.");
        }
        return;
    }
    let action = APP.with_borrow_mut(|s| {
        let kb = &mut s.keyboard;
        let action = kb.gestures.event(id, down, now);
        if action == Action::Fire
            && kb.gestures.triggers.get(&id) == Some(&Trigger::Hyper)
            && kb.started.is_some()
        {
            // The temporary keys must never absorb typing in the newly opened app.
            unsafe {
                kb.release();
            }
            kb.gestures.event(id, false, now);
        }
        action
    });
    match action {
        Action::Fire => run(id),
        Action::Schedule => schedule(id, now, 500),
        Action::Ignore => (),
    }
}
