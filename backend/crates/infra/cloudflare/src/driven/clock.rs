use application::ports::Clock;
use domain::Timestamp;
use worker::Date;

pub struct WorkerClock;

impl Clock for WorkerClock {
    async fn now(&self) -> Timestamp {
        Timestamp(Date::now().as_millis() / 1000)
    }
}
