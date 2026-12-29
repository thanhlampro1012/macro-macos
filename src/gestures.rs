use std::{
    collections::BTreeMap,
    time::{Duration, Instant},
};
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trigger {
    Press,
    Double,
    Hold,
    Hyper,
}

#[derive(Default)]
pub struct Gestures {
    pub triggers: BTreeMap<u32, Trigger>,
    held: BTreeMap<u32, Instant>,
    first: Option<(u32, Instant)>,
}

#[derive(PartialEq, Debug)]
pub enum Action {
    Ignore,
    Fire,
    Schedule,
}

impl Gestures {
    pub fn event(&mut self, id: u32, down: bool, now: Instant) -> Action {
        if !down {
            self.held.remove(&id);
            return Action::Ignore;
        }
        let Some(trigger) = self.triggers.get(&id) else {
            return Action::Ignore;
        };
        if self.held.contains_key(&id) {
            return Action::Ignore;
        }
        self.held.insert(id, now);
        let previous = self.first.take();
        match trigger {
            Trigger::Press | Trigger::Hyper => Action::Fire,
            Trigger::Hold => Action::Schedule,
            Trigger::Double => {
                if previous.is_some_and(|(key, time)| {
                    key == id && now.duration_since(time) <= Duration::from_millis(350)
                }) {
                    Action::Fire
                } else {
                    self.first = Some((id, now));
                    Action::Ignore
                }
            }
        }
    }
    pub fn still_held(&self, id: u32, press: Instant) -> bool {
        self.held.get(&id) == Some(&press)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn double_tap_requires_release_and_expires() {
        let mut g = Gestures::default();
        g.triggers.insert(1, Trigger::Double);
        let t = Instant::now();
        assert_eq!(g.event(1, true, t), Action::Ignore);
        assert_eq!(g.event(1, true, t), Action::Ignore);
        g.event(1, false, t);
        let later = t + Duration::from_millis(360);
        assert_eq!(g.event(1, true, later), Action::Ignore);
        g.event(1, false, later);
        assert_eq!(
            g.event(1, true, later + Duration::from_millis(120)),
            Action::Fire
        );
        g.event(1, false, later);
        assert_eq!(g.event(1, true, later), Action::Ignore);
    }
    #[test]
    fn release_or_switch_cancels_pending_hold() {
        let mut g = Gestures::default();
        g.triggers.insert(9, Trigger::Hold);
        let t = Instant::now();
        assert_eq!(g.event(9, true, t), Action::Schedule);
        assert!(g.still_held(9, t));
        g.event(9, false, t);
        assert!(!g.still_held(9, t));
        g.event(9, true, t + Duration::from_secs(1));
        assert!(!g.still_held(9, t));
        assert!(!Gestures::default().still_held(9, t));
    }
}
