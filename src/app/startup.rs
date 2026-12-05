use std::time::{Duration, Instant};

#[derive(Clone, Copy)]
pub(super) struct PendingStart {
    pub requested: Instant,
    deadline: Instant,
    pub input_stamp: u32,
    pub resume: bool,
}
#[derive(Debug, PartialEq)]
pub(super) enum Readiness {
    Wait,
    Ready,
    Cancel,
    Timeout,
}
impl PendingStart {
    pub fn new(now: Instant, input_stamp: u32, resume: bool) -> Self {
        Self {
            requested: now,
            deadline: now + Duration::from_secs(5),
            input_stamp,
            resume,
        }
    }
    pub fn readiness(self, now: Instant, desktop: bool, interrupted: bool) -> Readiness {
        if interrupted {
            Readiness::Cancel
        } else if desktop {
            Readiness::Ready
        } else if now >= self.deadline {
            Readiness::Timeout
        } else {
            Readiness::Wait
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn readiness_does_not_depend_on_icon_or_foreground_notifications() {
        let now = Instant::now();
        let start = PendingStart::new(now, 0, false);
        assert_eq!(start.readiness(now, false, false), Readiness::Wait);
        assert_eq!(
            start.readiness(now + Duration::from_secs(3), true, false),
            Readiness::Ready
        );
        assert_eq!(
            start.readiness(now + Duration::from_secs(5), true, false),
            Readiness::Ready
        );
        assert_eq!(
            start.readiness(now + Duration::from_secs(5), false, false),
            Readiness::Timeout
        );
        assert_eq!(start.readiness(now, true, true), Readiness::Cancel);
    }
}
