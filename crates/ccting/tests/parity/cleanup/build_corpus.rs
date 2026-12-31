//! The fixture corpus: a tiny local repository holding the folders the scenarios copy from, cached under the sandbox's
//! work folder where prepare-corpus.sh keeps the pinned corpus. Returns its commit.
use std::fs;
use std::path::Path;

use super::commit_tree::commit_tree;
use super::git::git;

pub fn build_corpus(root: &Path) -> String {
    let source = root.join("fixture/corpus");
    let commit = commit_tree(
        &source,
        &[
            (
                "apps/mootx01/Sources/MootInstallerCore/CodexMemory.swift",
                "enum CodexMemoryStore {}\n",
            ),
            (
                "apps/mootx01/Sources/MootInstallerCore/AgentPicker.swift",
                "struct AgentPicker {}\n",
            ),
            (
                "packages/kits/QueueKit/Queue.swift",
                "struct QueueKit {}\nfunc queueKitDepth() -> Int { 0 }\n",
            ),
            (
                "packages/kits/WorkPacketKit/WorkPacket.swift",
                "struct WorkPacket {}\nfunc workPacketDepth() -> Int { 0 }\n",
            ),
        ],
    );
    fs::create_dir_all(root.join("work")).unwrap();
    let from = source.display().to_string();
    let to = root.join("work/corpus").display().to_string();
    git(
        root,
        &[
            "clone",
            "--quiet",
            "--no-checkout",
            from.as_str(),
            to.as_str(),
        ],
    );
    commit
}
