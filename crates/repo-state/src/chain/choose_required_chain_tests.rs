use std::path::{Path, PathBuf};

use super::{choose_required_chain, RequiredChain, RequiredStep};
use crate::{ChangedPath, Layer, Lineage, Revision, SiblingWorkingCopy, Vcs, VcsError, WorkingCopyFiles};

struct ChainVcs(Result<Lineage, VcsError>);

impl Vcs for ChainVcs {
    fn lineage(&self, _: &Path) -> Result<Lineage, VcsError> {
        self.0.clone()
    }

    fn merge_base(&self, _: &Path, above: &Revision, tip: &Revision) -> Result<Option<Revision>, VcsError> {
        assert_eq!(above.0, "z2");
        match tip.0.as_str() {
            "m3" => Ok(Some(Revision("m2".into()))),
            "unrelated" => Ok(None),
            _ => unreachable!(),
        }
    }

    fn is_ancestor(&self, _: &Path, _: &Revision, _: &Revision) -> Result<bool, VcsError> {
        unreachable!()
    }

    fn revision(&self, _: &Path) -> Result<Revision, VcsError> {
        unreachable!()
    }
    fn changed_between(&self, _: &Path, _: &Revision, _: &Revision) -> Result<Vec<ChangedPath>, VcsError> {
        unreachable!()
    }
    fn dirty_paths(&self, _: &Path) -> Result<Vec<String>, VcsError> {
        unreachable!()
    }
    fn files(&self, _: &Path) -> Result<WorkingCopyFiles, VcsError> {
        unreachable!()
    }
    fn is_ignored(&self, _: &Path, _: &Path) -> Result<bool, VcsError> {
        unreachable!()
    }
    fn ignored_folders(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> {
        unreachable!()
    }
    fn ignore_rule_files(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> {
        unreachable!()
    }
    fn nested_repositories(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> {
        unreachable!()
    }
    fn untracked_folders(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> {
        unreachable!()
    }
    fn shared_store(&self, _: &Path) -> Result<PathBuf, VcsError> {
        unreachable!()
    }
    fn sibling_working_copies(&self, _: &Path) -> Result<Vec<SiblingWorkingCopy>, VcsError> {
        unreachable!()
    }
    fn working_copy_root(&self, _: &Path) -> Result<PathBuf, VcsError> {
        unreachable!()
    }
    fn revision_distance(&self, _: &Path, _: &Revision, _: &Revision) -> Result<u64, VcsError> {
        unreachable!()
    }
}

fn lineage(main: &str, base: Option<&str>) -> Result<Lineage, VcsError> {
    let layer = |name: &str, tip: &str, base: Option<&str>| Layer {
        branch: Some(name.into()),
        commit: Revision(tip.into()),
        base: base.map(|r| Revision(r.into())),
        changes: vec![],
    };
    Ok(Lineage::Layers(vec![
        layer("main", main, None),
        layer("zone", "z3", Some("m3")),
        layer("work", "h2", base),
    ]))
}

fn chain(own: &str, parent: &str, main: &str, zone: &str) -> RequiredChain {
    RequiredChain::Layers {
        head: Revision("h2".into()),
        branch: Some(own.into()),
        steps: vec![
            RequiredStep { branch: Some("main".into()), commit: Revision(main.into()) },
            RequiredStep { branch: Some(parent.into()), commit: Revision(zone.into()) },
        ],
    }
}

#[test]
fn choose_required_chain_by_shape_and_available_bases() {
    let current = lineage("m3", Some("z2"));
    let fresh = Ok(chain("work", "zone", "m2", "z2"));
    let old = chain("work", "zone", "m1", "z1");
    let missing = Err(VcsError::Failed("histories share no base".into()));
    for (case, answer, recorded, expected) in [
        ("own renamed", current.clone(), Some(chain("other", "zone", "m1", "z1")), fresh.clone()),
        ("parent renamed", current.clone(), Some(chain("work", "other", "m1", "z1")), fresh),
        ("same head", current, Some(old.clone()), Ok(old)),
        ("missing own base", lineage("m3", None), None, missing.clone()),
        ("missing lower base", lineage("unrelated", Some("z2")), None, missing),
        ("lineage error", Err(VcsError::Unavailable), None, Err(VcsError::Unavailable)),
    ] {
        assert_eq!(
            choose_required_chain(&ChainVcs(answer), Path::new("."), recorded.as_ref()),
            expected,
            "{case}"
        );
    }
}
