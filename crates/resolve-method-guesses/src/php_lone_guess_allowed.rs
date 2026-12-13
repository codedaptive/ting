//! `php_lone_guess_allowed`: may a PHP receiver take the one method of a name?

use crate::is_sender_receiver::is_sender_receiver;
use resolve_receiver_words::shares_receiver_word;
use resolve_php::php_receiver_reaches;
use ::resolve_base::context::ResolutionContext;
use ::shared::Node;

/// Whether the one method of a name, `only`, may be guessed for a PHP call on `receiver`, which nothing types (fork
/// name-matcher.ts:25432-25435, its untyped-receiver gate; `UNTYPED_RECEIVER_LANGUAGES`, :31764): the receiver is the
/// sender itself (`is_sender_receiver`), is named after the method's owner (`shares_receiver_word`), or is named after
/// a class whose ancestry holds the owner (`php_receiver_reaches`). `$request->has()` is the framework request's, not
/// a settings service's.
pub(crate) fn php_lone_guess_allowed(receiver: &str, only: &Node, ctx: &dyn ResolutionContext) -> bool {
    is_sender_receiver(receiver) || shares_receiver_word(receiver, only) || php_receiver_reaches(receiver, only, ctx)
}
