//! `untyped_lone_guess_allowed`: may a CFML or Ruby receiver take the one method of a name?

use crate::is_sender_receiver::is_sender_receiver;
use resolve_receiver_words::shares_receiver_word;
use shared_model::Node;

/// Whether the one method of a name, `only`, may be guessed for a CFML, CFScript or Ruby call on `receiver`, which
/// nothing types (fork name-matcher.ts:25409-25414, 25432-25435, its untyped-receiver gate;
/// `UNTYPED_RECEIVER_LANGUAGES`, :31764): the receiver is the sender itself (`is_sender_receiver`: `this`, `self`,
/// `self.class`) or, read whole, is named after the method's owner (`shares_receiver_word`). `server.keyExists()` is
/// the struct member function, not the one component method named `keyExists`; `web_push_request.legacy_encrypt` is
/// `WebPushRequest`'s, while rubocop's `node.loc` is no lone `loc` of the project.
pub(crate) fn untyped_lone_guess_allowed(receiver: &str, only: &Node) -> bool {
    is_sender_receiver(receiver) || shares_receiver_word(receiver, only)
}
