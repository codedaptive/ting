use ::server_core::protocol::QueuedPlace;

#[derive(Debug, Clone, PartialEq)]
pub enum WriteAnswer<T> {
    Done(T),
    Building(Option<QueuedPlace>),
    Guidance(String),
}
