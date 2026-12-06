//! What the days not moved to their own programs yet take from here.

// The shared code is compiled in as a module, not used as the `algo` crate: some of
// these days add methods of their own to its types, and only the crate that defines a
// type may do that.
#[path = "../../infra/algo/src/lib.rs"]
#[allow(dead_code)]
mod algo;
pub use algo::*;

pub mod files;
pub use files::*;

pub fn not_found() -> String {
    "Not found".to_string()
}
