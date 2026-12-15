use crate::ports::Clock;
use domain::Timestamp;

pub struct Ping<C: Clock> {
    clock: C,
}

impl<C: Clock> Ping<C> {
    pub fn new(clock: C) -> Self {
        Self { clock }
    }

    pub async fn run(&self) -> Timestamp {
        self.clock.now().await
    }
}
