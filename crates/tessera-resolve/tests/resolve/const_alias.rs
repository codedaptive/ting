//! The const-alias synthesis pass on a real store (`support::synth_index`): a module-level const (or `let`, `var`)
//! whose initializer only names a function (`a.f`, `cond ? a.f : b.g`, `a.f ?? b.g`, `a.f as T`, a bare name) gets
//! a heuristic `calls` edge to each function it can hold, tagged `synthesizedBy: "const-alias"`; one that names data,
//! a class, a call, an unbound receiver or a package member gets none. Ported from fork 4fdda779
//! `__tests__/const-alias-flow.test.ts:118-483`. Each project runs the whole store entry once (`synthesize`, every
//! registered pass) and reads the stored edges back.
//!
//! Left out, each for its reason: the `aliasedPaths` table (:80-116), a unit test of the initializer reader, ported as
//! unit-test rows in `crates/resolve/src/synthesis/const_alias/aliased_paths_tests.rs`; the sync cases (:485-559),
//! sync's; the named-symbol flow (`resolveNamedSymbolFlow`) and `describeSynthesizedHop` assertions, the tools
//! crates'. Where the fork checks a flow, the test checks the stored edges that flow walks instead.

use ::shared_model::{EdgeKind, NodeKind, Provenance};

use super::support::synth_index::SynthIndex;

const PATHS: &str = "function validateString(value: string) { if (typeof value !== 'string') throw new Error('x'); }
export const win32 = {
  extname(path: string): string {
    validateString(path);
    return path;
  },
  sep: '\\\\',
};
export const posix = {
  extname(path: string): string {
    validateString(path);
    return path;
  },
  sep: '/',
};
const isWin = false;
export const extname = (isWin ? win32.extname : posix.extname);
";

const MIME: &str = "import { extname } from './path';
export function getMime(path: string) {
  return extname(path);
}
";

/// A project indexed, resolved and synthesized: the whole store entry, once.
fn synthesized(files: &[(&str, &str)]) -> SynthIndex {
    let p = SynthIndex::new(files, true);
    p.synthesize();
    p
}

fn is_const_alias(e: &::shared_model::Edge) -> bool {
    e.metadata
        .as_ref()
        .and_then(|m| m.get("synthesizedBy"))
        .and_then(|v| v.as_str())
        == Some("const-alias")
}

/// The constant or variable `name` declared in `file`.
fn alias_node(p: &SynthIndex, file: &str, name: &str) -> ::shared_model::Node {
    p.store()
        .nodes_by_file(file)
        .expect("read nodes")
        .into_iter()
        .find(|n| n.name == name && matches!(n.kind, NodeKind::Constant | NodeKind::Variable))
        .unwrap_or_else(|| panic!("{file}: no constant or variable {name}"))
}

/// What the alias `name` in `file` links on to: `<file>:<qualified name>`, sorted (the fork's `aliasTargets`).
fn alias_targets(p: &SynthIndex, file: &str, name: &str) -> Vec<String> {
    let alias = alias_node(p, file, name);
    let mut out: Vec<String> = p
        .store()
        .edges_out(&alias.id, &[])
        .expect("read edges")
        .iter()
        .filter(|e| is_const_alias(e))
        .map(|e| match p.store().node_by_id(&e.target).expect("read a node") {
            Some(t) => format!("{}:{}", t.file_path, t.qualified_name),
            None => format!("?{}", e.target),
        })
        .collect();
    out.sort();
    out
}

/// The targets of `node`'s stored `calls` edges as `<file>:<qualified name>`, sorted.
fn calls_of(p: &SynthIndex, node: &::shared_model::Node) -> Vec<String> {
    let mut out: Vec<String> = p
        .calls_out(&node.id)
        .iter()
        .filter_map(|e| p.store().node_by_id(&e.target).expect("read a node"))
        .map(|t| format!("{}:{}", t.file_path, t.qualified_name))
        .collect();
    out.sort();
    out
}

fn strings(xs: &[&str]) -> Vec<String> {
    xs.iter().map(|s| s.to_string()).collect()
}

/// Each `(file, name, expected targets)` row checked on its own, the name as the message.
fn assert_rows(p: &SynthIndex, rows: &[(&str, &str, &[&str])]) {
    for (file, name, expected) in rows {
        assert_eq!(alias_targets(p, file, name), strings(expected), "{file}: {name}");
    }
}

pub(crate) mod conditional;
pub(crate) mod imports;
pub(crate) mod functions;
pub(crate) mod unbound;
pub(crate) mod non_aliases;
