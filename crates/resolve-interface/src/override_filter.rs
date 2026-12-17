//! `override_filter`: which same-named methods override an overloaded base method (4fdda779,
//! override-parameters.ts:37-105).

use std::cell::OnceCell;

use crate::compare_parameter_types::compare_parameter_types;
use crate::csharp_parameter_types::csharp_parameter_types;
use crate::fit::Fit;
use crate::signature_parameter_count::signature_parameter_count;
use ::resolve_base_model::context::ResolutionContext;
use ::resolve_base_generics::{type_parameters_in_scope, TypeParameterMemo};
use ::shared_model::{Language, Node};

/// The methods of `methods` that can override `base`, in their order. For a C# base, whose overrides repeat the
/// parameter list of the method they override:
///
/// - of the C#, Java, Kotlin and Scala methods, those with as many parameters as `base`, never one with another
///   count (a Java, Kotlin or Scala method's count read from its stored signature, `signature_parameter_count`);
/// - of those, the C# ones whose parameter types are `base`'s, when there are any;
/// - else the C# ones whose types can't be told apart from `base`'s (`compare_parameter_types`), the Java, Kotlin and
///   Scala ones, whose types aren't compared, and the methods of any other language, whose parameters aren't read.
///
/// A method whose own parameters can't be read is kept with those that might match. Every method when `base`'s
/// parameters can't be read, or `base` is no C# method: the fork also filters Java, Kotlin and Scala bases, by their
/// stored signatures, which this port does not read, so those keep every method, as Swift, Rust and the rest do.
pub(crate) fn override_filter<'a>(
    base: &Node,
    methods: &[&'a Node],
    ctx: &dyn ResolutionContext,
) -> Vec<&'a Node> {
    let want = (base.language == Language::Csharp)
        .then(|| csharp_parameter_types(base, ctx))
        .flatten();
    let Some(want) = want else {
        return methods.to_vec();
    };
    let scope = OnceCell::new();
    let scope_of = || {
        scope.get_or_init(|| type_parameters_in_scope(base, ctx, &TypeParameterMemo::default()))
    };
    let mut same = Vec::new();
    let mut maybe = Vec::new();
    for &method in methods {
        if method.language != Language::Csharp {
            if signature_parameter_count(method).is_none_or(|count| count == want.len()) {
                maybe.push(method);
            }
            continue;
        }
        let Some(have) = csharp_parameter_types(method, ctx) else {
            maybe.push(method);
            continue;
        };
        if have.len() != want.len() {
            continue;
        }
        match compare_parameter_types(&want, &have, &scope_of) {
            Fit::Same => same.push(method),
            Fit::Maybe => maybe.push(method),
            Fit::Differs => {}
        }
    }
    if same.is_empty() {
        maybe
    } else {
        same
    }
}
