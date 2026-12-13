//! `built_sources_of`: the source files a package's build output may be built from.

use std::sync::OnceLock;

use regex::Regex;

fn build_root() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"^(?:dist|build|lib|out|output|es|esm|cjs|umd)/").expect("static pattern")
    })
}

fn build_format() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"^(?:esm|cjs|es|mjs|module|modules|commonjs|types|typings|umd|node|browser|src)/",
        )
        .expect("static pattern")
    })
}

fn emitted_extension() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?:\.d)?\.(?:[cm]?[jt]s|[jt]sx)$").expect("static pattern"))
}

/// The extension-less source paths a build-output `target` of the package at `package_dir` may come from, most literal
/// first: the build folder mirrored under `src/` (vite's `dist/node/index.js` is `src/node/index`), then without a
/// format subfolder (`dist/esm/index.mjs` and `dist/types/index.d.ts` are `src/index`). The caller links one only if the
/// index holds it. Empty for a target outside a build folder.
pub fn built_sources_of(target: &str, package_dir: &str) -> Vec<String> {
    let prefix = if package_dir.is_empty() {
        String::new()
    } else {
        format!("{package_dir}/")
    };
    let Some(in_package) = target.strip_prefix(prefix.as_str()) else {
        return Vec::new();
    };
    let Some(root) = build_root().find(in_package) else {
        return Vec::new();
    };
    let mirrored = &in_package[root.end()..];
    let mut rests = vec![mirrored];
    if let Some(format) = build_format().find(mirrored) {
        rests.push(&mirrored[format.end()..]);
    }
    let mut out: Vec<String> = Vec::new();
    for rest in rests {
        let stem = emitted_extension().replace(rest, "");
        if stem.is_empty() || stem.starts_with("src/") {
            continue;
        }
        let source = format!("{prefix}src/{stem}");
        if !out.contains(&source) {
            out.push(source);
        }
    }
    out
}
