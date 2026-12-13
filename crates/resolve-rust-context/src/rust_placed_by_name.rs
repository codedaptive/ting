//! `rust_placed_by_name`: do the regular module rules place a Rust file?

use crate::is_rust_target_root::is_rust_target_root;
use crate::rust_file_under::rust_files_in;
use resolve_rust_layout::rust_join;
use resolve_rust_layout::rust_parent_dir;
use crate::rust_uses_of::rust_uses_of;
use resolve_scope_data::RustModBlock;
use crate::rust_cx::RustCx;

/// How many directories the walk tries for an owner whose inline modules lead down to the file: the file's own (a
/// `mod.rs`'s parent), then each one above.
const OWNER_LEVELS: usize = 4;

/// The last segment of a `/`-separated path.
fn base_name(p: &str) -> &str {
    p.rsplit('/').next().unwrap_or(p)
}

/// Whether `blocks` hold the inline modules `names` (outermost first) nested in one another from the file's top
/// level (fork 4fdda779 name-matcher.ts:10243-10253).
fn has_inline_modules(blocks: &[RustModBlock], names: &[&str]) -> bool {
    blocks.iter().any(|block| {
        let mut b = Some(block);
        for name in names.iter().rev() {
            match b {
                Some(x) if x.name == *name => b = x.parent.and_then(|i| blocks.get(i)),
                _ => return false,
            }
        }
        b.is_none()
    })
}

/// Whether a module owning directory `parent` (its `mod.rs`, the file named after it, or a crate root in it), other
/// than `file`, declares a plain `mod name;` inside the inline modules `inline` (outermost first; none: its top level).
fn owner_declares(parent: &str, name: &str, inline: &[&str], file: &str, cx: RustCx) -> bool {
    let mut owners = vec![rust_join(parent, "mod.rs")];
    if !parent.is_empty() {
        owners.push(format!("{parent}.rs"));
    }
    owners.extend(rust_files_in(parent, cx).iter().filter(|f| is_rust_target_root(f, cx)).cloned());
    owners.iter().filter(|owner| owner.as_str() != file && cx.ctx.file_exists(owner)).any(|owner| {
        let uses = rust_uses_of(owner, cx);
        uses.plain_mods.contains(name) && (inline.is_empty() || has_inline_modules(&uses.blocks, inline))
    })
}

/// Whether the regular rules place a Rust file (fork 4fdda779 name-matcher.ts:10210-10241): a crate root (or a file
/// with a `fn main` of its own, as a trybuild case is), or `name.rs` / `name/mod.rs` that a plain `mod name;` declares
/// in the module owning its directory, or in an inline module of the module owning a directory above it, whose names
/// make up the rest of the path (`mod components { pub mod home; }` in `src/main.rs` places `src/components/home.rs`).
/// Such a file is that module, whatever else loads it.
pub fn rust_placed_by_name(file: &str, cx: RustCx) -> bool {
    if is_rust_target_root(file, cx) || rust_uses_of(file, cx).main {
        return true;
    }
    let dir = rust_parent_dir(file);
    let is_mod = file == "mod.rs" || file.ends_with("/mod.rs");
    if is_mod && dir.is_empty() {
        return false;
    }
    let named = base_name(if is_mod { dir } else { file });
    let name = named.strip_suffix(".rs").filter(|n| !n.is_empty()).unwrap_or(named);
    let mut parent = if is_mod { rust_parent_dir(dir) } else { dir };
    let mut inline: Vec<&str> = Vec::new();
    for _ in 0..OWNER_LEVELS {
        if owner_declares(parent, name, &inline, file, cx) {
            return true;
        }
        if parent.is_empty() {
            break;
        }
        inline.insert(0, base_name(parent));
        parent = rust_parent_dir(parent);
    }
    false
}
