use std::time::{SystemTime, UNIX_EPOCH};

use application::ports::SendClock;
use domain::Timestamp;

pub struct SystemClock;

impl SendClock for SystemClock {
    async fn now(&self) -> Timestamp {
        let secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("Clock before 1970")
            .as_secs();
        Timestamp(secs)
    }
}
