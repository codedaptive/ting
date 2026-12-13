//! The per-session tokens-saved seam a tool is lent through `SessionCall::savings` (server spec rules
//! 24-28).

mod savings_session;
pub use savings_session::SavingsSession;
