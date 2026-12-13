//! `WrittenReceiver`: what `bare_call_receiver` reads a call as written on (fork `name-matcher.ts:4325`).

/// The fork's `{ receiver, links }`: the receiver a bare-named call is written on (`"self"` for the caller's own
/// object, `"globalThis.self"` for a JS global `self`, else its last 40 UTF-16 units), and the member names between
/// `this` (or `super`) and the method, `#` kept (`this.#a.b.m()` gives `["#a", "b"]`; empty when the receiver is
/// not a `this`/`super` chain).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WrittenReceiver {
    pub receiver: String,
    pub links: Vec<String>,
}
