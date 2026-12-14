//! Language choices made before and during a name lookup.
mod decision;
pub use decision::Decision;

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{ResolvedRef, UnresolvedRef};
use shared_model::{Language, Node};

#[cfg(feature = "contracts")]
pub mod contracts;

mod name_rules;
pub use name_rules::NameRules;
mod searches;
pub use searches::Searches;

/// A resolver borrows the run's caches. Only the driver knows their concrete types.
pub trait LanguageResolver {
    /// The distinct source languages handled by this resolver.
    fn languages(&self) -> &[Language];
    /// Decide a driver-level call before ordinary name matching. A decided miss ends the search.
    fn direct(&self, _r: &UnresolvedRef, _ctx: &dyn ResolutionContext) -> Option<Option<ResolvedRef>> {
        None
    }
    /// Apply call-site labels to the final gated answer, including direct calls.
    fn finish(&self, found: ResolvedRef, _r: &UnresolvedRef, _ctx: &dyn ResolutionContext) -> ResolvedRef {
        found
    }
    /// Decide an exclusive spelling or retain the line of an unread binding.
    fn before_name(&self, _r: &UnresolvedRef, _ctx: &dyn ResolutionContext) -> Decision {
        Decision::NotApplicable
    }
    /// After qualified names, an owned call ends matching even when there is no target.
    fn priority(&self, _r: &UnresolvedRef, _ctx: &dyn ResolutionContext) -> Option<Option<ResolvedRef>> {
        None
    }
    /// Look up the receiver. A miss here leaves exact matching open.
    fn receiver(&self, r: &UnresolvedRef, ctx: &dyn ResolutionContext, search: &Searches<'_>) -> Option<ResolvedRef>;
    /// Read the scope and overload rules once for this exact or fuzzy lookup.
    fn name_rules<'a>(&'a self, _r: &'a UnresolvedRef, _ctx: &'a dyn ResolutionContext, _fuzzy: bool) -> NameRules<'a> {
        NameRules::default()
    }
    /// May a unique fuzzy match answer after exact lookup misses?
    fn allows_fuzzy(&self) -> bool { false }
    /// Can a declaration of this language participate in a fuzzy search from any language?
    fn fuzzy_target(&self, _n: &Node, _ctx: &dyn ResolutionContext) -> bool {
        true
    }
    /// Can an import consider this declaration before ranking?
    fn importable(&self, _node: &Node, _ctx: &dyn ResolutionContext) -> bool {
        true
    }
    /// Can this reference name the selected declaration? A rejection ends the search.
    fn reachable(&self, _node: &Node, _r: &UnresolvedRef, _ctx: &dyn ResolutionContext) -> bool {
        true
    }
    /// Restrict exact matching to these local declarations. None allows the full pool.
    fn scope(&self, _r: &UnresolvedRef, _ctx: &dyn ResolutionContext) -> Option<Vec<String>> {
        None
    }
    /// Prefer an overload when the call supplies enough evidence.
    fn retarget(&self, found: ResolvedRef, _r: &UnresolvedRef, _ctx: &dyn ResolutionContext) -> ResolvedRef {
        found
    }
    /// Can a receiver reach a candidate whose name alone would be insufficient?
    fn reaches(&self, _receiver: &str, _candidate: &Node, _ctx: &dyn ResolutionContext) -> bool {
        false
    }
    /// Narrow or order methods on a known type before checking for ambiguity.
    fn typed_methods(&self, methods: Vec<Node>, _owner: &str, _ctx: &dyn ResolutionContext) -> Vec<Node> {
        methods
    }
    /// Supply additional supertypes when the graph has no edge for a conformance.
    fn conformances(&self, _owner: &Node, _ctx: &dyn ResolutionContext) -> Vec<String> {
        Vec::new()
    }
    /// Order candidate classes before trying their methods. Keep all candidates.
    fn classes(&self, classes: Vec<Node>, _name: &str, _r: &UnresolvedRef, _ctx: &dyn ResolutionContext,
               _capitalized: bool) -> Vec<Node> {
        classes
    }
    /// Order a class's own methods before matching the qualified name.
    fn methods(&self, methods: Vec<Node>, _class_call: bool) -> Vec<Node> {
        methods
    }
    /// An outer None requests the ordinary breadth-first supertype walk.
    fn ancestor(&self, _class: &Node, _method: &str, _ctx: &dyn ResolutionContext,
                _class_call: bool) -> Option<Option<Node>> {
        None
    }
    /// A receiver may denote an aliased class even after ordinary lookup misses.
    fn facade(&self, _class: &Node, _method: &str, _ctx: &dyn ResolutionContext) -> Option<Node> {
        None
    }
    /// Fall back to an inherited instance method when no direct method exists.
    fn instance(&self, _owner: &str, _method: &str, _r: &UnresolvedRef, _ctx: &dyn ResolutionContext) -> Option<Node> {
        None
    }

    /// A declared receiver can restrict the initial method pool without lowering confidence.
    fn restrict(&self, _methods: &mut Vec<Node>, _owner: &str, _r: &UnresolvedRef, _ctx: &dyn ResolutionContext) {}
    /// A method may be visible only inside its own library.
    fn exported(&self, _method: &Node, _file: &str, _ctx: &dyn ResolutionContext) -> bool {
        true
    }
    /// A receiver bound by an enclosing method may be a recursive call.
    fn recursive(&self, _method: &Node, _owner: &str, _r: &UnresolvedRef, _ctx: &dyn ResolutionContext) -> bool {
        false
    }
    /// A library call must not resolve to a project namesake.
    fn library(&self, _owner: &str, _method: &str, _r: &UnresolvedRef, _candidate: &Node) -> bool {
        false
    }
    /// Outside packages and namespaces prevent guesses after a class miss.
    fn imported(&self, _owner: &str, _r: &UnresolvedRef, _ctx: &dyn ResolutionContext) -> bool {
        false
    }
    /// An import can hide a same-file method from a receiver.
    fn binds(&self, _owner: &str, _r: &UnresolvedRef, _ctx: &dyn ResolutionContext) -> bool {
        false
    }
    /// Some capitalized class guesses require a local name or a unique owner.
    fn unnamed(&self, _class: &Node, _method: &str, _unique: bool, _r: &UnresolvedRef,
               _ctx: &dyn ResolutionContext) -> Option<Option<Node>> {
        None
    }
    /// Select a declaration file and flag runtime types. None denotes an outside declaration.
    fn type_site(&self, _owner: &str, _name: &str, _r: &UnresolvedRef,
                 _ctx: &dyn ResolutionContext) -> Option<(Option<String>, bool)> {
        Some((None, false))
    }
    /// A file can exclude a top-level extension before the candidate pool is counted.
    fn in_scope(&self, _method: &Node, _r: &UnresolvedRef, _ctx: &dyn ResolutionContext) -> bool {
        true
    }
    /// An operator on a primitive type cannot be guessed by its name.
    fn primitive(&self, _method: &Node, _r: &UnresolvedRef) -> bool {
        false
    }
    /// A project extension can explain a standard name when its labels match.
    fn extension(&self, _method: &Node, _r: &UnresolvedRef, _ctx: &dyn ResolutionContext) -> bool {
        false
    }
    /// Select the best of equally scored candidates in call-site order.
    fn tie(&self, methods: Vec<Node>, _r: &UnresolvedRef, _ctx: &dyn ResolutionContext) -> Option<Node> {
        methods.into_iter().next()
    }
}
