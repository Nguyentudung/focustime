//! Human-readable timer duration formatting.

/// Formats whole seconds as at least two-digit minutes and seconds.
/// Minutes are not capped at 99.
pub fn format_time(total_seconds: u64) -> String {
    let minutes = total_seconds / 60;
    let seconds = total_seconds % 60;

    format!("{minutes:02}:{seconds:02}")
}
