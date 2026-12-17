//! `pick_closest_jvm_candidate`: the same-FQN declaration nearest the importer (fork `pickClosestJvmCandidate`,
//! `import-resolver.ts:2719-2748`).

use std::borrow::Borrow;

use ::shared_model::Node;

/// The candidate whose directory shares the longest leading run of directories with `from_path`'s, an `expect`
/// declaration winning a tie, else the first. Keeps a Kotlin Multiplatform `expect`/`actual` import inside the
/// importer's own source set instead of an arbitrary platform `actual`.
///
/// # Panics
/// On an empty `candidates`; every caller passes a non-empty set.
pub(crate) fn pick_closest_jvm_candidate<'a, T: Borrow<Node>>(candidates: &'a [T], from_path: &str) -> &'a T {
    let from_dirs = dirs(from_path);
    let shared = |n: &Node| {
        from_dirs
            .iter()
            .zip(dirs(&n.file_path))
            .take_while(|(a, b)| **a == *b)
            .count()
    };
    let mut best = &candidates[0];
    let mut best_prox = shared(best.borrow());
    for c in &candidates[1..] {
        let prox = shared(c.borrow());
        if prox > best_prox || (prox == best_prox && is_expect(c.borrow()) && !is_expect(best.borrow())) {
            best = c;
            best_prox = prox;
        }
    }
    best
}

/// The directories of a `/`-separated path, the file name dropped.
fn dirs(path: &str) -> Vec<&str> {
    let mut parts: Vec<&str> = path.split('/').collect();
    parts.pop();
    parts
}

fn is_expect(n: &Node) -> bool {
    n.decorators
        .as_ref()
        .is_some_and(|d| d.iter().any(|x| x == "expect"))
}
