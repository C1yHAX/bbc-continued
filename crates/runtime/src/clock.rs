//! Milliseconds since the first call.

use std::sync::LazyLock;
use std::time::Instant;

static START: LazyLock<Instant> = LazyLock::new(Instant::now);

pub fn ms() -> u64 {
    START.elapsed().as_millis() as u64
}
