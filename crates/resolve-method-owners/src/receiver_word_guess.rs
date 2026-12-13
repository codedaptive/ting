//! `receiver_word_guess`: among several same-named methods, the one whose owner the receiver is named after.

use crate::owner_name::owner_name;
use crate::receiver_link::receiver_link;
use crate::receiver_names_owner::receiver_names_owner;
use crate::says_test_double::says_test_double;
use resolve_receiver_words::split_camel_case;
use resolve_rank::prefer_call_site_file;
use resolve_vbnet_source::break_vb_tie;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Language;
use ::shared::Node;

/// The words of the receiver link a guess scores owners against.
struct LinkWords {
    words: Vec<String>,
    /// The last word, lowercased: the receiver's head noun.
    head: Option<String>,
    /// The whole link, underscores dropped, lowercased.
    whole: String,
}

/// The method among `targets` whose owner's name best matches the receiver's words (fork `matchMethodCall` strategy
/// 3's scoring, name-matcher.ts:25447-25540), call-site file first so a tie keeps its own: one point per receiver word
/// among the owner's words, one more when the receiver's head noun is the owner's last word (`bookPage` is a Page),
/// two when the receiver spells the owner's whole name (`nodelist` a NodeList), one for the same language. The words
/// are those of the receiver's link (`receiver_link`); in an untyped Python attribute chain (`python_chain`) they are
/// its last segment as written, and an owner counts only when one of its words is the head noun, a trailing `s`
/// dropped on both, or its joined words are the whole link (`self.session` names a `SessionStore`, mealie's
/// `database.group_shopping_lists` no `GroupRepositoryAIProvider`; :25462, :25485-25486). A standard-library method
/// name (`std_name`) only counts an owner the receiver names; a test double's method only one the receiver or the
/// calling file names. Needs a score of two or more, and never the calling method itself. Among several owners at the
/// best score the first is the pick, except in VB.NET, where `break_vb_tie` picks among them (the caller's own file,
/// then its project, then the nearer directory) and there is no guess when it decides none (:25513-25517).
pub fn receiver_word_guess(
    targets: Vec<Node>,
    receiver: &str,
    std_name: bool,
    python_chain: bool,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<Node> {
    let link = if python_chain {
        receiver.rsplit('.').next().unwrap_or(receiver)
    } else {
        receiver_link(receiver)
    };
    let words = split_camel_case(link);
    let link_words = LinkWords {
        head: words.last().map(|w| w.to_lowercase()),
        whole: link.replace('_', "").to_lowercase(),
        words,
    };
    let caller_text = ctx.read_file(&r.file_path).unwrap_or_default();
    let mut tied: Vec<Node> = Vec::new();
    let mut best_score = 0;
    for method in prefer_call_site_file(targets, &r.file_path) {
        if std_name && !receiver_names_owner(receiver_link(receiver), &method, ctx) {
            continue;
        }
        let Some(score) = owner_score(&method, &link_words, python_chain, &caller_text, r) else {
            continue;
        };
        if score > best_score {
            best_score = score;
            tied = vec![method];
        } else if score == best_score {
            tied.push(method);
        }
    }
    if best_score < 2 {
        return None;
    }
    let best = if r.language == Language::Vbnet && tied.len() > 1 {
        break_vb_tie(tied, r, ctx)
    } else {
        tied.into_iter().next()
    };
    best.filter(|m| m.id != r.from_node_id)
}

/// `method`'s owner's score against the link's words, `None` when the owner may not be guessed: in a Python chain an
/// owner the head noun does not name, or a test double neither the receiver nor the calling file names.
fn owner_score(
    method: &Node,
    link: &LinkWords,
    python_chain: bool,
    caller_text: &str,
    r: &UnresolvedRef,
) -> Option<usize> {
    let owner = owner_name(method);
    let class_words = owner.map(split_camel_case).unwrap_or_default();
    let joined = class_words.concat().to_lowercase();
    if python_chain && !chain_names_owner(link, &class_words, &joined) {
        return None;
    }
    if says_test_double(&class_words.join(" "))
        && !link.words.iter().any(|w| says_test_double(w))
        && !caller_text.contains(owner.unwrap_or(""))
    {
        return None;
    }
    let mut score = link
        .words
        .iter()
        .filter(|w| class_words.iter().any(|cw| cw.eq_ignore_ascii_case(w)))
        .count();
    if link.head.is_some() && link.head == class_words.last().map(|w| w.to_lowercase()) {
        score += 1;
    }
    if !class_words.is_empty() && link.whole == joined {
        score += 2;
    }
    if method.language == r.language {
        score += 1;
    }
    Some(score)
}

/// Whether a Python chain's link names an owner (name-matcher.ts:25485-25486): an owner word equal to the head noun,
/// a trailing `s` dropped on both, or the whole link equal to the owner's joined words.
fn chain_names_owner(link: &LinkWords, class_words: &[String], joined: &str) -> bool {
    let Some(head) = &link.head else {
        return true;
    };
    let singular = |w: &str| {
        let lower = w.to_lowercase();
        lower.strip_suffix('s').map(str::to_string).unwrap_or(lower)
    };
    class_words.iter().any(|cw| singular(cw) == singular(head)) || link.whole == joined
}
