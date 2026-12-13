/// A numeric argument that was refused. It carries no reason: the caller writes the message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParseRefused;
