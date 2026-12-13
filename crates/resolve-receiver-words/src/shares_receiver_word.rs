//! `shares_receiver_word`: is a receiver named after a method's owner?

use crate::flat_word::flat_word;
use crate::names_owner_type::names_owner_type;
use crate::split_camel_case::split_camel_case;
use shared_model::Node;

/// Whether a receiver is named after the owner of `method`, case aside (fork `sharesReceiverWord`): the receiver's last
/// segment is the owner's name (`names_owner_type`: `cbsecurity` for CBSecurity, a trailing number aside), or they
/// share a word of three letters or more (`web_push_request` for WebPushRequest, `decodedImage` for UIImage).
/// Two-letter words are class prefixes (`SD`, `NS`, `UI`), not names.
pub fn shares_receiver_word(receiver: &str, method: &Node) -> bool {
    if names_owner_type(receiver, method) {
        return true;
    }
    let Some((owner_path, _)) = method.qualified_name.rsplit_once("::") else {
        return false;
    };
    let owner_words: Vec<String> = split_camel_case(owner_path)
        .iter()
        .map(|w| flat_word(w))
        .filter(|w| w.len() > 2)
        .collect();
    split_camel_case(receiver)
        .iter()
        .any(|w| owner_words.contains(&flat_word(w)))
}
