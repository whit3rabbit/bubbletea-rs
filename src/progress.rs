//! # Progress Helpers
//!
//! The parts of a progress bar that are easy to get subtly wrong, as plain
//! functions and values. They use only the standard library, so an app that
//! wants one bar does not need a widget crate.
//!
//! Nothing here draws, owns a timer or reads the clock:
//! [the `bar` function](crate::progress::bar) returns a string for `view()`, and
//! [the `Rate` type](crate::progress::Rate) takes the current time as an argument, so
//! models stay testable without sleeping.
//!
//! ## Example
//!
//! ```rust
//! use bubbletea_rs::progress::{bar, format_bytes, format_duration, Rate};
//! use std::time::{Duration, Instant};
//!
//! let start = Instant::now();
//! let mut rate = Rate::new(0, start);
//!
//! // In update(), whenever progress arrives:
//! let (done, total) = (2 * 1024 * 1024, 8 * 1024 * 1024);
//! let now = start + Duration::from_secs(2);
//! rate.record(done, now);
//!
//! // In view():
//! let eta = rate.eta(total, now).map_or("--:--:--".into(), format_duration);
//! let line = format!(
//!     "{} {}/s {eta}",
//!     bar(40, done as f64 / total as f64),
//!     format_bytes(rate.per_sec(now) as u64),
//! );
//! assert!(line.ends_with("1.00 MiB/s 00:00:06"));
//! ```

use crate::gradient::gradient_filled_segment;
use std::time::{Duration, Instant};

/// Renders a bar exactly `width` columns wide, using Charm's default gradient
/// for the filled part and `░` for the rest.
///
/// `percent` runs from 0.0 to 1.0 and is clamped. NaN counts as 0, because
/// `0 / 0` is what an unknown total produces and must not reach the screen.
///
/// The label is left to the caller, so its width has to be subtracted from the
/// space available.
///
/// # Examples
///
/// ```rust
/// use bubbletea_rs::progress::bar;
///
/// let percent = 0.5;
/// let line = format!("{} {:>3.0}%", bar(40, percent), percent * 100.0);
/// assert!(line.ends_with("░  50%"));
/// ```
pub fn bar(width: usize, percent: f64) -> String {
    let percent = if percent.is_nan() {
        0.0
    } else {
        percent.clamp(0.0, 1.0)
    };
    let filled = (width as f64 * percent).round() as usize;
    let mut out = gradient_filled_segment(filled, '█');
    out.extend(std::iter::repeat_n('░', width.saturating_sub(filled)));
    out
}

/// Smoothed speed and time remaining.
///
/// A plain `done / elapsed` average reacts slowly when speed changes, and the
/// speed of the last chunk alone is too noisy to read. This keeps an average
/// weighted by *time*, so it does not depend on how often progress is reported:
/// data older than 15 seconds carries 10% of the weight. When progress stalls
/// the reported speed decays instead of freezing at its last value.
///
/// The algorithm is the one indicatif uses.
#[derive(Debug, Clone)]
pub struct Rate {
    smoothed: f64,
    double_smoothed: f64,
    position: u64,
    last: Instant,
    start: Instant,
}

/// Weight left on data that is `age` old.
fn weight(age: Duration) -> f64 {
    0.1_f64.powf(age.as_secs_f64() / 15.0)
}

impl Rate {
    /// Starts measuring at `position`. Pass the real starting point when
    /// resuming, so work done earlier does not count as speed.
    pub fn new(position: u64, now: Instant) -> Self {
        Self {
            smoothed: 0.0,
            double_smoothed: 0.0,
            position,
            last: now,
            start: now,
        }
    }

    /// Records the current position. Moving backwards restarts the measurement.
    pub fn record(&mut self, position: u64, now: Instant) {
        if position < self.position {
            *self = Self::new(position, now);
            return;
        }
        let elapsed = now.saturating_duration_since(self.last);
        // With no time passed the speed is undefined. Skipping keeps the old
        // position, so the next call still counts this progress.
        if position == self.position || elapsed.is_zero() {
            return;
        }

        let keep = weight(elapsed);
        let speed = (position - self.position) as f64 / elapsed.as_secs_f64();
        self.smoothed = self.smoothed * keep + speed * (1.0 - keep);
        self.double_smoothed =
            self.double_smoothed * keep + self.smoothed / self.bias(now) * (1.0 - keep);
        self.position = position;
        self.last = now;
    }

    /// Units per second at `now`.
    pub fn per_sec(&self, now: Instant) -> f64 {
        let bias = self.bias(now);
        if bias <= 0.0 {
            return 0.0;
        }
        // Counts the time since the last record as time without progress.
        let keep = weight(now.saturating_duration_since(self.last));
        (self.double_smoothed * keep + self.smoothed * keep / bias * (1.0 - keep)) / bias
    }

    /// Time left until `total`, or `None` while the speed is unknown.
    pub fn eta(&self, total: u64, now: Instant) -> Option<Duration> {
        let left = total.saturating_sub(self.position);
        if left == 0 {
            return Some(Duration::ZERO);
        }
        Duration::try_from_secs_f64(left as f64 / self.per_sec(now)).ok()
    }

    /// The averages start at zero, which drags early readings down. Dividing by
    /// the weight collected so far corrects for that.
    fn bias(&self, now: Instant) -> f64 {
        1.0 - weight(now.saturating_duration_since(self.start))
    }
}

/// Formats a byte count with binary units: `512 B`, `1.50 MiB`.
///
/// # Examples
///
/// ```rust
/// use bubbletea_rs::progress::format_bytes;
///
/// assert_eq!(format_bytes(512), "512 B");
/// assert_eq!(format_bytes(1_572_864), "1.50 MiB");
/// ```
pub fn format_bytes(bytes: u64) -> String {
    const UNITS: [&str; 7] = ["B", "KiB", "MiB", "GiB", "TiB", "PiB", "EiB"];
    let (mut value, mut unit) = (bytes as f64, 0);
    // Compares the rounded value, so 1023.999 KiB prints as 1.00 MiB rather
    // than 1024.00 KiB.
    while unit < UNITS.len() - 1 && (value * 100.0).round() >= 102_400.0 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{bytes} B")
    } else {
        format!("{value:.2} {}", UNITS[unit])
    }
}

/// Formats a duration as `HH:MM:SS`, with a `2d ` prefix from one day up.
///
/// The width stays constant below one day, so text after it does not jitter.
///
/// # Examples
///
/// ```rust
/// use bubbletea_rs::progress::format_duration;
/// use std::time::Duration;
///
/// assert_eq!(format_duration(Duration::from_secs(3_725)), "01:02:05");
/// assert_eq!(format_duration(Duration::from_secs(90_000)), "1d 01:00:00");
/// ```
pub fn format_duration(duration: Duration) -> String {
    let secs = duration.as_secs();
    let clock = format!(
        "{:02}:{:02}:{:02}",
        secs / 3600 % 24,
        secs / 60 % 60,
        secs % 60
    );
    match secs / 86_400 {
        0 => clock,
        days => format!("{days}d {clock}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SEC: Duration = Duration::from_secs(1);

    #[test]
    fn bar_matches_the_code_it_replaces_in_the_examples() {
        for width in 0..=120usize {
            for step in -5..=105 {
                let percent = step as f64 / 100.0;
                let clamped = percent.clamp(0.0, 1.0);
                let filled = (width as f64 * clamped).round() as usize;
                let expected = format!(
                    "{}{}",
                    gradient_filled_segment(filled, '█'),
                    "░".repeat(width.saturating_sub(filled))
                );
                assert_eq!(bar(width, percent), expected, "{width} at {percent}");
            }
        }
    }

    #[test]
    fn bar_treats_nan_as_empty() {
        assert_eq!(bar(4, f64::NAN), "░░░░");
        assert_eq!(bar(4, f64::NEG_INFINITY), "░░░░");
        assert_eq!(bar(4, f64::INFINITY), bar(4, 1.0));
    }

    /// A steady 100 units per second for ten seconds.
    fn steady() -> (Rate, Instant) {
        let mut now = Instant::now();
        let mut rate = Rate::new(0, now);
        for i in 1..=10 {
            now += SEC;
            rate.record(i * 100, now);
        }
        (rate, now)
    }

    #[test]
    fn rate_is_right_from_the_first_reading() {
        let start = Instant::now();
        let mut rate = Rate::new(0, start);
        assert_eq!(rate.per_sec(start), 0.0);
        assert_eq!(rate.eta(100, start), None);

        rate.record(100, start + SEC);
        assert!((rate.per_sec(start + SEC) - 100.0).abs() < 1e-6);

        let (rate, now) = steady();
        assert!((rate.per_sec(now) - 100.0).abs() < 1e-6);
        assert_eq!(rate.eta(1_500, now).unwrap().as_secs_f64().round(), 5.0);
        assert_eq!(rate.eta(1_000, now), Some(Duration::ZERO));
        assert_eq!(rate.eta(0, now), Some(Duration::ZERO));
    }

    #[test]
    fn rate_decays_when_progress_stalls() {
        let (rate, now) = steady();
        let after = |secs| rate.per_sec(now + SEC * secs);
        assert!(after(5) < 100.0);
        assert!(after(15) < after(5));
        assert!(after(60) < 1.0);
    }

    #[test]
    fn rate_ignores_work_done_before_it_started() {
        let start = Instant::now();
        let mut rate = Rate::new(1_000_000, start);
        rate.record(1_000_100, start + SEC);
        assert!((rate.per_sec(start + SEC) - 100.0).abs() < 1e-6);
    }

    #[test]
    fn rate_restarts_when_moving_backwards() {
        let (mut rate, now) = steady();
        rate.record(10, now);
        assert_eq!(rate.per_sec(now), 0.0);
        rate.record(20, now + SEC);
        assert!((rate.per_sec(now + SEC) - 10.0).abs() < 1e-6);
    }

    #[test]
    fn rate_keeps_progress_reported_at_the_same_instant() {
        let start = Instant::now();
        let mut rate = Rate::new(0, start);
        rate.record(50, start);
        rate.record(100, start + SEC);
        assert!((rate.per_sec(start + SEC) - 100.0).abs() < 1e-6);
    }

    #[test]
    fn bytes_move_up_a_unit_before_reaching_1024() {
        assert_eq!(format_bytes(0), "0 B");
        assert_eq!(format_bytes(1023), "1023 B");
        assert_eq!(format_bytes(1024), "1.00 KiB");
        assert_eq!(format_bytes(1024 * 1024 - 1), "1.00 MiB");
        assert_eq!(format_bytes(u64::MAX), "16.00 EiB");
    }

    #[test]
    fn durations_roll_over_to_days() {
        assert_eq!(format_duration(Duration::from_millis(999)), "00:00:00");
        assert_eq!(format_duration(SEC * 86_399), "23:59:59");
        assert_eq!(format_duration(SEC * 86_400), "1d 00:00:00");
    }
}
