//! `match_jvm_receiver_call`: a Java, Kotlin or Scala `receiver.method` call through the receiver's declared type.

use resolve_method_on_type::TypeSearch;
use crate::java_field_chain_type::java_field_chain_type;
use crate::java_field_type::java_field_type;
use crate::java_type_ref::java_type_ref;
use crate::jvm_local_receiver_type::jvm_local_receiver_type;
use crate::match_java_static_field_call::match_java_static_field_call;
use crate::names_method_owner::names_method_owner;
use resolve_method_owners::is_undeclared_type_name;
use resolve_method_on_type::resolve_method_on_type;
use resolve_member_types::infer_member_receiver_type;
use resolve_member_types::is_member_typed_language;
use resolve_member_types::type_parameter_bound;
use resolve_type_memo::SwiftMemo;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::ResolvedBy;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;
use shared_model::EdgeKind;
use shared_model::Language;
use shared_model::ReferenceKind;

/// The confidence of a method found on the receiver's declared type (the fork's value).
const TYPED_CONFIDENCE: f64 = 0.9;

/// An identifier (`[A-Za-z_$][\w$]*`).
fn word(s: &str) -> bool {
    s.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_' || c == '$')
        && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'$')
}

/// `receiver.method`, the receiver dotted words and the method `\w+`.
fn split_call(name: &str) -> Option<(&str, &str)> {
    let (receiver, method) = name.rsplit_once('.')?;
    let receiver_ok = receiver.split('.').all(word);
    let method_ok = !method.is_empty() && method.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');
    (receiver_ok && method_ok).then_some((receiver, method))
}

/// One identifier (not `this` or `super`), `this.<identifier>`, or in Java `Outer.this.<identifier>`.
fn is_single_receiver(receiver: &str, language: Language) -> bool {
    match receiver.split('.').collect::<Vec<_>>().as_slice() {
        [one] => *one != "this" && *one != "super",
        ["this", _] => true,
        [_, "this", _] => language == Language::Java,
        _ => false,
    }
}

/// A single receiver's declared type, in fork order: its local declaration (not for a `this.` field); in Java a field
/// of the class around the call or a class around that (`java_field_type`); in Java and Kotlin a member of the class
/// or its supertypes (`infer_member_receiver_type`), where a lowercase (built-in) type decides no target. In Java and
/// Kotlin a type no method owner is named that is a type parameter there is its bound, or decides no target with none.
fn declared_type(receiver: &str, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<Option<String>> {
    let local = (!receiver.contains("this.")).then(|| jvm_local_receiver_type(receiver, r, ctx)).flatten();
    let field = || (r.language == Language::Java).then(|| java_field_type(receiver, r, ctx)).flatten();
    let type_name = match local.or_else(field) {
        Some(found) => found,
        None if r.language == Language::Scala => return None,
        None => {
            let member = infer_member_receiver_type(receiver, r, ctx)?;
            if member.starts_with(|c: char| c.is_ascii_lowercase()) {
                return Some(None);
            }
            member
        }
    };
    if !is_member_typed_language(r.language) || names_method_owner(&type_name, ctx) {
        return Some(Some(type_name));
    }
    Some(type_parameter_bound(&type_name, r, ctx).unwrap_or(Some(type_name)))
}

/// The method on the type `chain` and its supertypes (0.9, instance-method); else a type no project class is named
/// (`is_undeclared_type_name`) decides no target; else undecided.
fn on_type(
    chain: &str,
    method: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    swift: &SwiftMemo,
) -> Option<Option<ResolvedRef>> {
    if let Some(found) = resolve_method_on_type(chain, method, r, ctx, TypeSearch { memo: swift, resolver: None }, TYPED_CONFIDENCE, ResolvedBy::InstanceMethod) {
        return Some(Some(found));
    }
    let last = chain.rsplit(['.', ':']).next().unwrap_or(chain);
    is_undeclared_type_name(last, r, ctx).then_some(None)
}

/// A Java, Kotlin or Scala call `receiver.method` through the receiver's declared type (fork `matchMethodCall`,
/// `name-matcher.ts:24560-24897,25003-25025`, its JVM branches). `None` leaves the call to the later strategies;
/// `Some(None)` decides it has no project target; `Some(Some(_))` is the edge.
///
/// A Java receiver of more than one word is first a static field (`match_java_static_field_call`, `TypeName.INT`),
/// then a chain of fields (`java_field_chain_type`, `builder.javadoc`), whose library hop decides no target; Kotlin and
/// Scala take only single receivers. A single receiver's type (`declared_type`) is, in Java, the project type it names
/// (`java_type_ref`, with the file's imports), a library one deciding no target; then the method on it (`on_type`).
///
/// Not ported: the fork's import-FQN preference in `resolveMethodOnType` and a pinned declaration's own method first,
/// the supertype walk of a nested Java chain, Java lambda parameter types, Kotlin call-result locals
/// (`kotlinLocalCallResultType`), Kotlin's number bitwise members and Scala's other-language-constructor check.
pub fn match_jvm_receiver_call(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    swift: &SwiftMemo,
) -> Option<Option<ResolvedRef>> {
    if r.reference_kind != ReferenceKind::Edge(EdgeKind::Calls)
        || !matches!(r.language, Language::Java | Language::Kotlin | Language::Scala)
    {
        return None;
    }
    let (receiver, method) = split_call(&r.reference_name)?;
    if !is_single_receiver(receiver, r.language) {
        if r.language != Language::Java {
            return None;
        }
        if let Some(decided) = match_java_static_field_call(receiver, method, r, ctx, swift) {
            return Some(decided);
        }
        return match java_field_chain_type(receiver, r, ctx)? {
            Some(chain) => on_type(&chain, method, r, ctx, swift),
            None => Some(None),
        };
    }
    let Some(type_name) = declared_type(receiver, r, ctx)? else {
        return Some(None);
    };
    if r.language != Language::Java {
        return on_type(&type_name, method, r, ctx, swift);
    }
    match java_type_ref(&type_name, &r.file_path, ctx) {
        Some(chain) => on_type(&chain, method, r, ctx, swift),
        None => Some(None),
    }
}
