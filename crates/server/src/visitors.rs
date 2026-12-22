//! The limit of requests a visitor (somebody who is not signed in) may make: per address and per minute, counted in
//! the memory of the process. It protects the public routes of a tenant (the Home, the catalog, the public pages)
//! from a client that asks too much; a signed-in person is not counted.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};

const WINDOW: Duration = Duration::from_secs(60);
/// beyond this many addresses the table is cleaned of the windows that have ended
const CLEAN_AT: usize = 20_000;

static HITS: LazyLock<Mutex<HashMap<String, (Instant, u32)>>> = LazyLock::new(Mutex::default);

/// Counts one request of `ip`. `Err(seconds)` is how long to wait when the limit is reached; a `limit` of 0 admits all.
pub fn admit(ip: &str, limit: u32) -> Result<(), u64> {
    if limit == 0 {
        return Ok(());
    }
    let now = Instant::now();
    let mut hits = HITS.lock().unwrap_or_else(|e| e.into_inner());
    if hits.len() > CLEAN_AT {
        hits.retain(|_, (start, _)| now.duration_since(*start) < WINDOW);
    }
    let e = hits.entry(ip.to_string()).or_insert((now, 0));
    if now.duration_since(e.0) >= WINDOW {
        *e = (now, 0);
    }
    if e.1 >= limit {
        return Err(WINDOW.saturating_sub(now.duration_since(e.0)).as_secs().max(1));
    }
    e.1 += 1;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::admit;

    #[test]
    fn an_address_is_stopped_after_its_limit_and_others_are_not() {
        for _ in 0..3 {
            assert!(admit("test-visitor-a", 3).is_ok());
        }
        assert!(admit("test-visitor-a", 3).is_err());
        assert!(admit("test-visitor-b", 3).is_ok());
        // a limit of 0 is no limit
        for _ in 0..10 {
            assert!(admit("test-visitor-c", 0).is_ok());
        }
    }
}
