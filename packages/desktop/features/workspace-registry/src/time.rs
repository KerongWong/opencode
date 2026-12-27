//! STAT-05 relative time: four buckets, floored, future clamped to now.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RelativeAge {
    Now,
    Minutes(i64),
    Hours(i64),
    Days(i64),
}

impl RelativeAge {
    /// `now_ms` and `then_ms` are wall-clock milliseconds. The comparison uses `now_minute_ms` as
    /// the shared clock (a value aligned to a minute) and the session's exact activity time.
    pub fn of(now_ms: i64, then_ms: i64) -> Self {
        let delta = now_ms.saturating_sub(then_ms).max(0);
        let seconds = delta / 1_000;
        if seconds < 60 {
            Self::Now
        } else if seconds < 3_600 {
            Self::Minutes(seconds / 60)
        } else if seconds < 86_400 {
            Self::Hours(seconds / 3_600)
        } else {
            Self::Days(seconds / 86_400)
        }
    }

    pub fn label(self) -> String {
        match self {
            Self::Now => opencode_i18n::t!("rune.registry.time.now").to_owned(),
            Self::Minutes(count) => {
                opencode_i18n::t!("rune.registry.time.minutes", count = count)
            }
            Self::Hours(count) => opencode_i18n::t!("rune.registry.time.hours", count = count),
            Self::Days(count) => opencode_i18n::t!("rune.registry.time.days", count = count),
        }
    }
}

pub fn label(now_ms: i64, then_ms: i64) -> String {
    RelativeAge::of(now_ms, then_ms).label()
}
