//! `pick_jvm_declaration`: which of a name's Kotlin Multiplatform declarations a JVM import reaches (fork
//! `pickJvmDeclaration`, `import-resolver.ts:2760-2793`).

use super::kmp_build_target::kmp_build_target;
use super::kmp_source_set::kmp_source_set;
use super::pick_closest_jvm_candidate::pick_closest_jvm_candidate;
use resolve_base_model::types::UnresolvedRef;
use ::shared_model::{Language, Node};

/// Kotlin Multiplatform targets that build for the JVM (fork `KMP_JVM_TARGET`, `import-resolver.ts:2761`).
const KMP_JVM_TARGETS: [&str; 3] = ["android", "jvm", "desktop"];

/// Which of a declaration's same-named Kotlin Multiplatform declarations a JVM reference reaches. A file compiled for
/// common code sees the `expect`, so commonMain and commonTest keep the nearest declaration, the `expect` on a tie.
/// Anything built for a platform sees the `actual`: Kotlin of that target's source sets its own (an androidUnitTest the
/// androidMain one) or that of a target it builds on (`iosArm64Main` from `iosMain`), and with neither the nearest
/// declaration, as an intermediate source set sees the `expect`. Java, and a Kotlin module with no source sets of its own (`src/main`,
/// `src/test`), run against JVM bytecode, where no `expect` exists: there the JVM target's `actual` its path names
/// (Android's when the path says `android`), else a JVM one that is not Android's.
///
/// # Panics
/// On an empty `declarations`; the caller passes the candidates of a qualified name it found.
pub(crate) fn pick_jvm_declaration<'a>(declarations: &'a [Node], r: &UnresolvedRef) -> &'a Node {
    let actuals: Vec<&Node> = declarations.iter().filter(|n| has_decorator(n, "actual")).collect();
    if actuals.is_empty() || actuals.len() == declarations.len() {
        return pick_closest_jvm_candidate(declarations, &r.file_path);
    }
    let target = kmp_source_set(&r.file_path).map(kmp_build_target);
    let is_java = r.language == Language::Java;
    if target.is_some_and(|t| t.starts_with("common")) || (target.is_none() && !is_java) {
        return pick_closest_jvm_candidate(declarations, &r.file_path);
    }
    let own: Vec<&Node> = actuals.iter().copied().filter(|n| Some(target_of(n)) == target).collect();
    if !own.is_empty() {
        return *pick_closest_jvm_candidate(&own, &r.file_path);
    }
    match target {
        Some(t) if !is_java && t != "main" && t != "test" => pick_inherited_actual(declarations, &actuals, t, &r.file_path),
        _ => pick_jvm_actual(&actuals, &r.file_path),
    }
}

/// For Kotlin of a platform target with no `actual` of its own: the `actual` of a target it builds on (`iosMain`'s
/// for `iosArm64`), else the nearest declaration, as an intermediate source set sees the `expect`.
fn pick_inherited_actual<'a>(declarations: &'a [Node], actuals: &[&'a Node], target: &str, from_path: &str) -> &'a Node {
    let above: Vec<&Node> = actuals
        .iter()
        .copied()
        .filter(|n| !target_of(n).is_empty() && target.starts_with(target_of(n)))
        .collect();
    if above.is_empty() {
        pick_closest_jvm_candidate(declarations, from_path)
    } else {
        *pick_closest_jvm_candidate(&above, from_path)
    }
}

/// For a reference running on the JVM: the `actual`s of the JVM targets, narrowed to Android's when the path names
/// Android and to the others when it does not; each step falls back to the wider set when it would leave none.
fn pick_jvm_actual<'a>(actuals: &[&'a Node], from_path: &str) -> &'a Node {
    let jvm: Vec<&Node> = actuals
        .iter()
        .copied()
        .filter(|n| KMP_JVM_TARGETS.iter().any(|t| target_of(n).starts_with(t)))
        .collect();
    let android = from_path.to_ascii_lowercase().contains("android");
    let named: Vec<&Node> = jvm.iter().copied().filter(|n| target_of(n).starts_with("android") == android).collect();
    let pool = [named, jvm].into_iter().find(|set| !set.is_empty()).unwrap_or_else(|| actuals.to_vec());
    *pick_closest_jvm_candidate(&pool, from_path)
}

/// The build target of the source set a declaration's file is in; `""` outside any source set.
fn target_of(n: &Node) -> &str {
    kmp_build_target(kmp_source_set(&n.file_path).unwrap_or(""))
}

fn has_decorator(n: &Node, name: &str) -> bool {
    n.decorators.as_ref().is_some_and(|d| d.iter().any(|x| x == name))
}
