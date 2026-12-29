// Isolated CLI diagnostics. Send Carbon events only to this app, never to other processes.
use super::*;
use std::time::Instant;
#[link(name = "Carbon", kind = "framework")]
extern "C" {
    fn CreateEvent(
        allocator: Id,
        class: u32,
        kind: u32,
        when: f64,
        attributes: u32,
        event: *mut Id,
    ) -> i32;
    fn SetEventParameter(event: Id, name: u32, kind: u32, size: u32, data: *const Pair) -> i32;
    fn SendEventToEventTarget(event: Id, target: Id) -> i32;
    fn ReleaseEvent(event: Id) -> u32;
}
pub(super) const ID: u32 = u32::MAX;
thread_local! {static START:RefCell<Option<Instant>>=const {RefCell::new(None)};}

pub(super) extern "C" fn tick(_: Id) {
    let mut event = NIL;
    unsafe {
        let payload = Pair(SIGNATURE, ID);
        let ok = CreateEvent(NIL, u32::from_be_bytes(*b"keyb"), 5, 0., 0, &mut event) == 0
            && SetEventParameter(
                event,
                u32::from_be_bytes(*b"----"),
                u32::from_be_bytes(*b"hkid"),
                8,
                &payload,
            ) == 0;
        START.with_borrow_mut(|start| *start = Some(Instant::now()));
        if !ok || SendEventToEventTarget(event, GetEventDispatcherTarget()) != 0 {
            eprintln!("Unable to dispatch local test event");
            std::process::exit(2);
        }
        ReleaseEvent(event);
    }
}
pub(super) unsafe fn ack() {
    if let Some(start) = START.with_borrow_mut(Option::take) {
        println!("PROBE_US {}", start.elapsed().as_micros());
        dispatch_after_f(
            dispatch_time(0, 1_000_000_000),
            addr_of!(_dispatch_main_q),
            NIL,
            tick,
        );
    }
}
