//! Human-readable timer duration formatting.

/// Formats whole seconds as at least two-digit minutes and seconds.
/// Minutes are not capped at 99.
pub fn format_time(total_seconds: u64) -> String {
    let minutes = total_seconds / 60;
    let seconds = total_seconds % 60;

    format!("{minutes:02}:{seconds:02}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_zero_minute_boundary_and_long_durations() {
        assert_eq!(format_time(0), "00:00");
        assert_eq!(format_time(59), "00:59");
        assert_eq!(format_time(60), "01:00");
        assert_eq!(format_time(6000), "100:00");
    }
}
