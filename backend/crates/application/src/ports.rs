use domain::Timestamp;

#[trait_variant::make(SendClock: Send)]
pub trait Clock {
    async fn now(&self) -> Timestamp;
}
