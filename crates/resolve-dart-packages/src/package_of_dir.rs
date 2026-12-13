//! `package_of_dir`: the pub package a directory belongs to.

use crate::library_cx::LibraryCx;
use crate::parent_dir::parent_dir;
use resolve_dart_directives::PubPackage;

/// The package of the nearest pubspec.yaml at or above project-relative `dir` that names one, never above the project
/// root (fork `packageOfDir`, `dart-libraries.ts:419-439`). Every directory walked keeps the answer.
pub fn package_of_dir(dir: &str, cx: &mut LibraryCx<'_>) -> Option<PubPackage> {
    let mut walked = Vec::new();
    let mut d = dir;
    let found = loop {
        if let Some(known) = cx.memo.package_of_dir.get(d) {
            break known.clone();
        }
        walked.push(d.to_owned());
        let pubspec = if d.is_empty() { "pubspec.yaml".to_owned() } else { format!("{d}/pubspec.yaml") };
        if let Some(name) = pubspec_name(&pubspec, cx) {
            break Some(PubPackage { name, root: d.to_owned() });
        }
        if d.is_empty() {
            break None;
        }
        d = parent_dir(d);
    };
    for d in walked {
        cx.memo.package_of_dir.insert(d, found.clone());
    }
    found
}

/// The fork's `PUBSPEC_NAME`, `^name[ \t]*:[ \t]*['"]?([A-Za-z_]\w*)` on any line (`dart-libraries.ts:416`), of the
/// pubspec at `pubspec` when it exists.
fn pubspec_name(pubspec: &str, cx: &mut LibraryCx<'_>) -> Option<String> {
    if !cx.ctx.file_exists(pubspec) {
        return None;
    }
    let file = cx.files.file(cx.ctx, pubspec)?;
    file.lines.iter().find_map(|line| {
        let value = line.strip_prefix("name")?.trim_start_matches([' ', '\t']).strip_prefix(':')?;
        let value = value.trim_start_matches([' ', '\t']);
        let value = value.strip_prefix(['\'', '"']).unwrap_or(value);
        let len = value.bytes().take_while(|c| c.is_ascii_alphanumeric() || *c == b'_').count();
        let name = &value[..len];
        name.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_').then(|| name.to_owned())
    })
}
