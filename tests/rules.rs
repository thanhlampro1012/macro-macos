#[allow(dead_code)]
#[path = "../src/gestures.rs"]
mod gestures;
#[allow(dead_code)]
#[path = "../src/rules.rs"]
mod rules;
use rules::{parse, Step};

#[test]
fn simulated_day_of_mixed_gestures() {
    use gestures::{Action, Gestures, Trigger};
    let mut g = Gestures::default();
    g.triggers.extend([
        (1, Trigger::Press),
        (2, Trigger::Double),
        (3, Trigger::Hold),
        (4, Trigger::Hyper),
    ]);
    let start = Instant::now();
    for second in 0..86400 {
        let now = start + Duration::from_secs(second);
        let id = (second % 4 + 1) as u32;
        let event = g.event(id, true, now);
        assert_eq!(g.event(id, true, now), Action::Ignore);
        match id {
            2 => {
                assert_eq!(event, Action::Ignore);
                g.event(id, false, now + Duration::from_millis(60));
                assert_eq!(
                    g.event(id, true, now + Duration::from_millis(180)),
                    Action::Fire
                );
            }
            3 => {
                assert_eq!(event, Action::Schedule);
                assert!(g.still_held(id, now));
            }
            _ => assert_eq!(event, Action::Fire),
        }
        g.event(id, false, now + Duration::from_millis(610));
        assert!(!g.still_held(id, now));
    }
}
#[test]
fn validates_native_triggers() {
    let plan=parse("hyper\t8\t1\t6912\turl\thttps://example.org\nmap\t57\t109\nhold\t9\t8\t2304\tpath\t%2F\ndouble\t10\t9\t2304\tpath\t%2F").unwrap();
    assert_eq!(plan.triggers[&8], gestures::Trigger::Hyper);
    assert_eq!(plan.triggers[&9], gestures::Trigger::Hold);
    assert_eq!(plan.triggers[&10], gestures::Trigger::Double);
    assert_eq!(plan.mappings[&0x700000039], 0x70000006d);
    assert!(parse("map\t4\t109").is_none());
    assert!(parse("hyper\t8\t1\t256\tpath\t%2F").is_none());
    assert!(parse("hold\t0\t1\t256\tpath\t%2F").is_none());
}
use std::{
    process::{Command, Stdio},
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::{Duration, Instant},
};

#[test]
fn stop_interrupts_a_long_pause_and_skips_following_steps() {
    let cancel = AtomicBool::new(false);
    let start = Instant::now();
    thread::scope(|s| {
        s.spawn(|| {
            thread::sleep(Duration::from_millis(60));
            cancel.store(true, Ordering::Release);
        });
        let result = rules::run(&[Step::Wait(3000), Step::Open("invalid".into())], &cancel);
        assert_eq!(result.unwrap_err(), rules::CANCELLED);
    });
    assert!(start.elapsed() < Duration::from_secs(2));
}

#[test]
fn timeout_and_stop_reap_child_processes() {
    if std::env::var_os("PHIMNHANH_CHILD").is_some() {
        thread::sleep(Duration::from_secs(5));
        return;
    }
    for stop in [false, true] {
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "timeout_and_stop_reap_child_processes"])
            .env("PHIMNHANH_CHILD", "1")
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        let result = rules::wait_for(
            &mut child,
            &AtomicBool::new(stop),
            Duration::from_millis(120),
        );
        let message = result.unwrap_err();
        assert_eq!(message == rules::CANCELLED, stop);
        assert!(child.try_wait().unwrap().is_some());
    }
}

#[test]
fn reads_ordered_steps_and_usb_usage_ids() {
    let rows="key\t42\t0\t2304\tpath\t%2FApplications%2FSafari.app\twait\t500\tshortcut\tH%E1%BB%8Dc%20t%E1%BA%ADp\nmap\t57\t41";
    let plan = parse(rows).unwrap();
    assert_eq!(plan.hotkeys, [(42, 0, 2304)]);
    assert_eq!(plan.mappings[&0x700000039], 0x700000029);
    assert!(matches!(&plan.tasks[&42][0],Step::Open(s) if s=="/Applications/Safari.app"));
    assert!(matches!(&plan.tasks[&42][1], Step::Wait(500)));
    assert!(matches!(&plan.tasks[&42][2],Step::Shortcut(s) if s=="Học tập"));
}
#[test]
fn rejects_unexpected_commands_and_unsafe_arguments() {
    for action in [
        "url\tfile%3A%2F%2Fetc",
        "path\t-a",
        "shortcut\t--help",
        "wait\t60001",
        "shell\texec",
        "url\t%00",
        "path\t%ZZ",
    ] {
        assert!(parse(&format!("key\t1\t2\t2304\t{action}")).is_none());
    }
    assert!(parse("key\t1\t2\t0\tpath\t%2F").is_none());
    assert!(parse("map\t57\t57").is_none());
    assert!(parse("map\t57\t41\nmap\t57\t42").is_none());
    assert!(parse("").unwrap().tasks.is_empty());
}
