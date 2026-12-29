use std::{collections::BTreeMap, process::Command};

pub type Keys = BTreeMap<u64, u64>;
const INVALID: &str = "Không đọc được cấu hình bàn phím. Đã giữ nguyên các phím.";
const DENIED: &str = "macOS chưa áp dụng đổi phím. Kiểm tra quyền Input Monitoring rồi thử lại.";
const HIDUTIL: &str = "/usr/bin/hidutil";

// hidutil normally prints an OpenStep array of dictionaries, not JSON.
fn read_pairs(output: &str) -> Option<Keys> {
    let raw = output.trim();
    if matches!(raw, "(null)" | "null") {
        return Some(Keys::new());
    }
    let mut rest = raw.strip_prefix('(')?.strip_suffix(')')?.trim();
    let mut keys = Keys::new();
    while !rest.is_empty() {
        let (pair, tail) = rest.strip_prefix('{')?.split_once('}')?;
        let (mut src, mut dst) = (None, None);
        for property in pair.split(';').map(str::trim).filter(|s| !s.is_empty()) {
            let (name, value) = property.split_once('=')?;
            let number = value.trim().trim_matches('"');
            let n = match number.strip_prefix("0x") {
                Some(hex) => u64::from_str_radix(hex, 16).ok()?,
                None => number.parse().ok()?,
            };
            match name.trim().trim_matches('"') {
                "HIDKeyboardModifierMappingSrc" if src.is_none() => src = Some(n),
                "HIDKeyboardModifierMappingDst" if dst.is_none() => dst = Some(n),
                _ => return None,
            }
        }
        if keys.insert(src?, dst?).is_some() {
            return None;
        }
        rest = tail.trim().trim_start_matches(',').trim();
    }
    Some(keys)
}

fn read() -> Result<Keys, &'static str> {
    let out = Command::new(HIDUTIL)
        .args(["property", "--get", "UserKeyMapping"])
        .output()
        .map_err(|_| INVALID)?;
    if !out.status.success() {
        return Err(INVALID);
    }
    read_pairs(&String::from_utf8_lossy(&out.stdout)).ok_or(INVALID)
}

fn merge(mut current: Keys, owned: &Keys, next: &Keys) -> Result<Keys, &'static str> {
    for (src, dst) in owned {
        if current.get(src) == Some(dst) {
            current.remove(src);
        }
    }
    for (src, dst) in next {
        if current.insert(*src, *dst).is_some() {
            return Err("Phím nguồn đang được công cụ khác đổi. Hãy chọn phím khác.");
        }
    }
    Ok(current)
}

#[derive(Default)]
pub struct Remapper {
    owned: Keys,
    pending: Vec<(u64, u64)>,
}

// Persist both sides of a transition before changing HID settings. On recovery
// remove only exact pairs that still match, preserving any later external edits.
fn journal(previous: &Keys, next: &Keys) -> String {
    previous
        .iter()
        .chain(next)
        .map(|(src, dst)| format!("{src},{dst}"))
        .collect::<Vec<_>>()
        .join(";")
}

fn parse_journal(raw: &str) -> Result<Vec<(u64, u64)>, &'static str> {
    if raw.is_empty() {
        return Ok(Vec::new());
    }
    let usage = |s: &str| {
        s.parse::<u64>()
            .ok()
            .filter(
                |v| matches!(*v,0x700000004..=0x700000065|0x70000006d|0x7000000e0..=0x7000000e7),
            )
            .ok_or(INVALID)
    };
    raw.split(';')
        .map(|entry| {
            let (src, dst) = entry.split_once(',').ok_or(INVALID)?;
            Ok((usage(src)?, usage(dst)?))
        })
        .collect()
}

fn matched(current: &Keys, pending: &[(u64, u64)]) -> Keys {
    pending
        .iter()
        .copied()
        .filter(|(src, dst)| current.get(src) == Some(dst))
        .collect()
}

impl Remapper {
    pub fn load_journal(&mut self, raw: &str) -> Result<(), &'static str> {
        self.pending = parse_journal(raw)?;
        Ok(())
    }

    pub fn apply(&mut self, next: Keys, persist: fn(&str) -> bool) -> Result<(), &'static str> {
        if self.owned.is_empty() && next.is_empty() && self.pending.is_empty() {
            return Ok(());
        }
        let current = read()?;
        if !self.pending.is_empty() {
            self.owned = matched(&current, &self.pending);
        }
        let wanted = merge(current.clone(), &self.owned, &next)?;
        if current != wanted {
            let raw = journal(&self.owned, &next);
            if !persist(&raw) {
                return Err("Không thể lưu bản phục hồi. Đã giữ nguyên bàn phím.");
            }
            self.pending = parse_journal(&raw)?;
            let pairs = wanted.iter().map(|(src,dst)| format!(
                r#"{{"HIDKeyboardModifierMappingSrc":{src},"HIDKeyboardModifierMappingDst":{dst}}}"#
            )).collect::<Vec<_>>().join(",");
            let json = format!(r#"{{"UserKeyMapping":[{pairs}]}}"#);
            let out = Command::new(HIDUTIL)
                .args(["property", "--set", &json])
                .output()
                .map_err(|_| DENIED)?;
            if !out.status.success() {
                return Err(DENIED);
            }
            if read()? != wanted {
                return Err(DENIED);
            }
        }
        self.owned = next;
        self.pending.clear();
        if !persist(&journal(&self.owned, &Keys::new())) {
            return Err("Không ghi được trạng thái khôi phục. Hãy kiểm tra dung lượng ổ đĩa.");
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn interrupted_change_restores_only_our_matching_pairs() {
        let caps = 0x700000039;
        let old = Keys::from([(caps, 0x700000029)]);
        let new = Keys::from([(caps, 0x70000002b)]);
        let log = parse_journal(&journal(&old, &new)).unwrap();
        for mut current in [old, new] {
            current.insert(12, 15);
            let owned = matched(&current, &log);
            assert_eq!(
                merge(current, &owned, &Keys::new()).unwrap(),
                Keys::from([(12, 15)])
            );
        }
        assert!(matched(&Keys::from([(caps, 0x700000005)]), &log).is_empty());
        assert!(parse_journal("1,2").is_err());
    }
    #[test]
    fn parses_hidutil_and_rejects_unexpected_data() {
        assert_eq!(read_pairs("(null)\n"), Some(Keys::new()));
        assert_eq!(read_pairs("(\n)"), Some(Keys::new()));
        let text = "(\n { HIDKeyboardModifierMappingDst = 30064771113;\n HIDKeyboardModifierMappingSrc = 0x700000039; }, { HIDKeyboardModifierMappingSrc = 1; HIDKeyboardModifierMappingDst = 4; }\n)";
        assert_eq!(
            read_pairs(text),
            Some(Keys::from([(0x700000039, 30064771113), (1, 4)]))
        );
        assert!(read_pairs("failed").is_none());
        assert!(read_pairs("({unknown=0;})").is_none());
    }
    #[test]
    fn keeps_external_changes_and_refuses_conflicts() {
        let ours = Keys::from([(1, 2)]);
        let user = Keys::from([(3, 4)]);
        let combined = merge(user.clone(), &Keys::new(), &ours).unwrap();
        assert_eq!(merge(combined, &ours, &Keys::new()).unwrap(), user);
        let changed = Keys::from([(1, 5)]);
        assert_eq!(
            merge(changed.clone(), &ours, &Keys::new()).unwrap(),
            changed
        );
        assert!(merge(changed, &ours, &ours).is_err());
    }
}
