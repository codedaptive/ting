#[derive(Debug, Clone, PartialEq)]
pub enum WriteAnswer<T> {
    Done(T),
    Building(Option<u32>),
}
