//! Expected guidance shared by tests of the server and its clients.

use ::shared::PROGRAM_NAME;
use std::path::Path;

pub fn building_text(root: &Path) -> String {
    format!(
        "Ting is building the index for {}. It is not ready yet; use your built-in tools \
         (Read/Grep/Glob) for this codebase meanwhile, and retry Ting here later; a large \
         repository takes minutes to build.",
        root.display()
    )
}

pub fn worktree_text(path: &Path, worktree: &Path) -> String {
    format!(
        "The project at {} isn't indexed with Ting yet: it is in the git worktree ({}), \
         which has no index of its own, and Ting could not give it one (the copy from another worktree of its \
         repository failed, the build failed, or automatic indexing is off), so Ting cannot query it \
         now. Use your built-in tools (Read/Grep/Glob) for that codebase \
         meanwhile. The next Ting call here tries again where it can: a failed copy is retried on the \
         next call. If it keeps failing, the user can run '{PROGRAM_NAME} init' in a \
         worktree of this repository to index it by hand.",
        path.display(), worktree.display()
    )
}

pub fn unbuilt_text(path: &Path, root: &Path, unsafe_reason: Option<&str>) -> String {
    let why = match unsafe_reason.filter(|reason| !reason.is_empty()) {
        Some(reason) => format!(
            "Ting does not build an index for {} ({reason}), which is too broad or too sensitive to index",
            root.display()
        ),
        None => format!(
            "the build of the index for {} failed, and Ting will not retry it until the Ting server restarts",
            root.display()
        ),
    };
    format!(
        "The directory at {} isn't indexed with Ting, and {why}. \
         Use your built-in tools (Read/Grep/Glob) for code in it. \
         A project inside {} is indexed when you name it: pass a projectPath that is a git repository \
         inside it, or a directory the user has set up with '{PROGRAM_NAME} init'.",
        path.display(), root.display()
    )
}
