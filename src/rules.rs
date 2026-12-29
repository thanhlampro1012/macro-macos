use crate::gestures::Trigger;
use std::{
    collections::BTreeMap,
    process::{Child, Command, Stdio},
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::{Duration, Instant},
};

#[derive(Clone)]
pub enum Step {
    Open(String),
    Shortcut(String),
    Wait(u64),
}

#[derive(Default)]
pub struct Plan {
    pub triggers: BTreeMap<u32, Trigger>,
    pub hotkeys: Vec<(u32, u32, u32)>,
    pub mappings: BTreeMap<u64, u64>,
    pub tasks: BTreeMap<u32, Vec<Step>>,
}

// UI sends one tab-separated row per rule. Step values are percent-encoded.
fn decode(s: &str) -> Option<String> {
    let mut output = Vec::new();
    let mut bytes = s.bytes();
    while let Some(b) = bytes.next() {
        output.push(if b == b'%' {
            let hi = (bytes.next()? as char).to_digit(16)?;
            let lo = (bytes.next()? as char).to_digit(16)?;
            (hi * 16 + lo) as u8
        } else {
            b
        });
    }
    let value = String::from_utf8(output).ok()?;
    (!value.is_empty() && !value.contains('\0')).then_some(value)
}

pub fn parse(rows: &str) -> Option<Plan> {
    let mut plan = Plan::default();
    for row in rows.lines() {
        let mut fields = row.split('\t');
        match fields.next()? {
            "map" => {
                let src: u64 = fields.next()?.parse().ok()?;
                let dst: u64 = fields.next()?.parse().ok()?;
                if src == dst
                    || ((src, dst) != (57, 109)
                        && ![src, dst].iter().all(|k| matches!(k, 4..=101 | 224..=231)))
                    || plan
                        .mappings
                        .insert(0x700000000 | src, 0x700000000 | dst)
                        .is_some()
                {
                    return None;
                }
            }
            mode @ ("key" | "double" | "hold" | "hyper") => {
                let id: u32 = fields.next()?.parse().ok()?;
                let key: u32 = fields.next()?.parse().ok()?;
                let flags: u32 = fields.next()?.parse().ok()?;
                if id == 0 || key > 126 || flags & !0x1b00 != 0 || flags & 0x1900 == 0 {
                    return None;
                }
                let trigger = match mode {
                    "double" => Trigger::Double,
                    "hold" => Trigger::Hold,
                    "hyper" if flags == 0x1b00 => Trigger::Hyper,
                    "hyper" => return None,
                    _ => Trigger::Press,
                };
                plan.triggers.insert(id, trigger);
                let mut steps = Vec::new();
                while let Some(kind) = fields.next() {
                    let val = decode(fields.next()?)?;
                    steps.push(match kind {
                        "path" if val.starts_with('/') => Step::Open(val),
                        "url" if val.starts_with("https://") || val.starts_with("http://") => {
                            Step::Open(val)
                        }
                        "shortcut" if !val.starts_with('-') => Step::Shortcut(val),
                        "wait" => Step::Wait(
                            val.parse::<u64>()
                                .ok()
                                .filter(|n| (100..=60000).contains(n))?,
                        ),
                        _ => return None,
                    });
                }
                if steps.is_empty() || steps.len() > 30 || plan.tasks.insert(id, steps).is_some() {
                    return None;
                }
                plan.hotkeys.push((id, key, flags));
            }
            _ => return None,
        }
    }
    Some(plan)
}

pub const CANCELLED: &str = "Đã dừng chuỗi thao tác.";
const TIMEOUT: &str = "Quá thời gian chờ.";
const POLL: Duration = Duration::from_millis(40);

fn delay(duration: Duration, cancel: &AtomicBool) -> Result<(), &'static str> {
    let start = Instant::now();
    loop {
        if cancel.load(Ordering::Acquire) {
            return Err(CANCELLED);
        }
        let left = duration.saturating_sub(start.elapsed());
        if left.is_zero() {
            return Ok(());
        }
        thread::sleep(left.min(POLL));
    }
}

pub fn wait_for(
    child: &mut Child,
    cancel: &AtomicBool,
    timeout: Duration,
) -> Result<bool, &'static str> {
    let start = Instant::now();
    let reason = loop {
        match child.try_wait() {
            Ok(Some(status)) => return Ok(status.success()),
            Ok(None) => (),
            Err(_) => break "Không đọc được trạng thái tiến trình.",
        }
        if cancel.load(Ordering::Acquire) {
            break CANCELLED;
        }
        if start.elapsed() >= timeout {
            break TIMEOUT;
        }
        thread::sleep(POLL);
    };
    if child.kill().is_ok() {
        let _ = child.wait();
    }
    Err(reason)
}

pub fn run(steps: &[Step], cancel: &AtomicBool) -> Result<(), String> {
    for (i, step) in steps.iter().enumerate() {
        if cancel.load(Ordering::Acquire) {
            return Err(CANCELLED.into());
        }
        let (program, args, reason) = match step {
            Step::Open(value) => (
                "/usr/bin/open",
                vec![value.as_str()],
                "Không mở được đích đã chọn.",
            ),
            Step::Shortcut(name) => (
                "/usr/bin/shortcuts",
                vec!["run", name.as_str()],
                "Kiểm tra tên và quyền của Apple Shortcut.",
            ),
            Step::Wait(ms) => {
                delay(Duration::from_millis(*ms), cancel)?;
                continue;
            }
        };
        let mut child = Command::new(program)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|_| format!("Bước {}. {reason}", i + 1))?;
        match wait_for(&mut child, cancel, Duration::from_secs(120)) {
            Ok(true) => (),
            Err(CANCELLED) => return Err(CANCELLED.into()),
            Err(message) => return Err(format!("Bước {}. {message}", i + 1)),
            Ok(false) => return Err(format!("Bước {}. {reason}", i + 1)),
        }
    }
    Ok(())
}
