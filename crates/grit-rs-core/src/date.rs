//! Date helpers — re-exported from `mirt_core::date`.

pub use mirt_core::date::*;

/// Today's date as `YYYY-MM-DD`, with an explicit UTC fallback for
/// infallible UI boundaries.
///
/// mirt-core 0.18 makes `today()` fallible when the OS cannot provide a local
/// offset. Interactive callers that used grit's old infallible helper can use
/// this function to retain the former UTC fallback without hiding the error
/// from callers that want the fallible `today()` API.
pub fn today_or_utc() -> String {
    mirt_core::date::today().unwrap_or_else(|_| {
        mirt_core::date::format_date(&OffsetDateTime::now_utc().date()).unwrap_or_default()
    })
}
