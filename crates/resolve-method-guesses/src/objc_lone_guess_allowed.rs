//! `objc_lone_guess_allowed`: may an Objective-C receiver take the one method of a name?

use crate::is_sender_receiver::is_sender_receiver;
use resolve_receiver_words::shares_receiver_word;
use resolve_objc::objc_receiver_reaches;
use ::resolve_base::context::ResolutionContext;
use ::shared::Node;

/// Whether the one method of a name, `only`, may be guessed for an Objective-C call on `receiver`, which nothing types
/// (fork name-matcher.ts:25432-25434, its untyped-receiver gate): the receiver is the sender itself
/// (`is_sender_receiver`), is named after the method's owner (`shares_receiver_word`), or its class or property type reaches the owner (`objc_receiver_reaches`).
pub(crate) fn objc_lone_guess_allowed(receiver: &str, only: &Node, ctx: &dyn ResolutionContext) -> bool {
    is_sender_receiver(receiver)
        || shares_receiver_word(receiver, only)
        || objc_receiver_reaches(receiver, only, ctx)
}
