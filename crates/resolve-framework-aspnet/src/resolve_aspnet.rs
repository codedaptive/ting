//! ASP.NET's name conventions (fork 4fdda779 src/resolution/frameworks/csharp.ts:71-138, 399-428).

use resolve_visibility::pick_by_name_and_kind;
use resolve_csharp_scope::csharp_type_arity_fits;
use resolve_name_memo::ExactNameMemo;
use ::resolve_base_model::context::ResolutionContext;
use ::resolve_base_model::types::{ResolvedBy, ResolvedRef, UnresolvedRef};
use ::shared_model::NodeKind;

const CONTROLLER_DIRS: &[&str] = &["/Controllers/"];
const SERVICE_DIRS: &[&str] = &["/Services/", "/Service/", "/Application/"];
const REPO_DIRS: &[&str] = &["/Repositories/", "/Repository/", "/Data/", "/Infrastructure/"];
const MODEL_DIRS: &[&str] = &["/Models/", "/Model/", "/Entities/", "/Entity/", "/Domain/"];
const VIEWMODEL_DIRS: &[&str] = &["/ViewModels/", "/ViewModel/", "/DTOs/", "/Dto/"];

const CLASS_KINDS: &[NodeKind] = &[NodeKind::Class];
const SERVICE_KINDS: &[NodeKind] = &[NodeKind::Class, NodeKind::Interface];

/// csharp.ts:113 `^[A-Z][a-zA-Z]+$`: an ASCII capital, then one or more ASCII letters.
fn is_model_name(name: &str) -> bool {
    let bytes = name.as_bytes();
    bytes.len() >= 2 && bytes[0].is_ascii_uppercase() && bytes[1..].iter().all(u8::is_ascii_alphabetic)
}

/// For a C# or Razor reference (the registry gates the languages), the first convention whose name test holds and
/// whose pick finds a target, in the fork's order: `*Controller` (class, 0.85), `*Service` or an `I`-prefixed name
/// (class or interface, 0.85), `*Repository` (class or interface, 0.85), a capitalized letters-only name (class,
/// 0.7), `*ViewModel` or `*Dto` (class, 0.8), each preferring its folders. A Razor component tag `<BlazoredToast>`
/// reaches the partial class of `BlazoredToast.razor.cs` by the model rule.
pub(crate) fn resolve_aspnet(r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<ResolvedRef> {
    let name = r.reference_name.as_str();
    let patterns: [(bool, &[NodeKind], &[&str], f64); 5] = [
        (name.ends_with("Controller"), CLASS_KINDS, CONTROLLER_DIRS, 0.85),
        (name.ends_with("Service") || (name.starts_with('I') && name.len() > 1), SERVICE_KINDS, SERVICE_DIRS, 0.85),
        (name.ends_with("Repository"), SERVICE_KINDS, REPO_DIRS, 0.85),
        (is_model_name(name), CLASS_KINDS, MODEL_DIRS, 0.7),
        (name.ends_with("ViewModel") || name.ends_with("Dto"), CLASS_KINDS, VIEWMODEL_DIRS, 0.8),
    ];
    patterns.into_iter().filter(|(applies, ..)| *applies).find_map(|(_, kinds, dirs, confidence)| {
        let picked = resolve_by_name_and_kind(r, kinds, dirs, ctx)?;
        Some(ResolvedRef::new(r, &picked, confidence, ResolvedBy::Framework))
    })
}

/// The framework name pick (`pick_by_name_and_kind`), refused when the type it picks declares a different number of
/// type arguments than the reference writes (csharp.ts:410-428, `csharp_type_arity_fits`). The arity rule reads the
/// files through a memo of its own, as a framework resolver carries none.
fn resolve_by_name_and_kind(
    r: &UnresolvedRef,
    kinds: &[NodeKind],
    dirs: &[&str],
    ctx: &dyn ResolutionContext,
) -> Option<String> {
    let picked = pick_by_name_and_kind(r, kinds, dirs, ctx)?;
    let fits = ctx
        .get_node_by_id(&picked)
        .is_none_or(|ty| csharp_type_arity_fits(&ty, r, ctx, &ExactNameMemo::default()));
    fits.then_some(picked)
}
