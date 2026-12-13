//! `RubyMemo`: what Ruby's scope reading works out, kept for whoever holds the memo.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use crate::ruby_mixins::RubyMixins;
use shared_model::Node;

/// The fork's per-context memos of Ruby's scope reading (`name-matcher.ts` at 4fdda779): each answer is worked out
/// once per memo. The resolver keeps one in its `ExactNameMemo`; the exact-name filter, the member-call strategies and
/// the typed receiver step's ancestry lookup (`resolve_method_on_ruby_type`) read it.
#[derive(Debug, Default)]
pub struct RubyMemo {
    /// `RUBY_MIXINS` (`name-matcher.ts:8904`): a class or module declaration's mixins, by node id.
    pub mixins: Mutex<HashMap<String, Arc<RubyMixins>>>,
    /// `RUBY_ANCESTRY` (`8852`): a qualified name's ancestry, keyed by the name and whether it is an instance's.
    pub ancestry: Mutex<HashMap<(String, bool), Arc<[String]>>>,
    /// `RUBY_METHOD_OWNERS` (`8996`): per method name, the Ruby methods of that name by owner.
    pub method_owners: Mutex<HashMap<String, Arc<HashMap<String, Vec<Node>>>>>,
    /// `RUBY_FILE_SCOPES` (`9024`): per file, its classes and modules, smallest span first.
    pub file_scopes: Mutex<HashMap<String, Arc<[Node]>>>,
}
