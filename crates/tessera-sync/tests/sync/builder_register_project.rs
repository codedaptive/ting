//! Tests of `register_project` and `register_project_over`, layer records, replaced index removal,
//! `unregister_project`, and `copy_in_applies` on real registry files (zone integration tests).

use ::builder_registry::{
    copy_in_applies, layer_path, project_layer_of, record_path, register_project,
    unregister_project, RegisterOptions,
};
use index_data::ProjectKind;
use shared::test_support::TempDir;
use std::path::Path;

fn seeded_options() -> RegisterOptions {
    RegisterOptions {
        seeded: true,
        common_dir: Some("/common/first".into()),
        seed_nonce: Some("first-nonce".into()),
        ..RegisterOptions::default()
    }
}

fn first_registration(state: &Path, root: &Path) -> ::builder_registry::RegisteredProject {
    register_project(state, root, &seeded_options()).unwrap()
}

mod registration;
use registration::*;

mod refusal;
use refusal::*;

mod worktrees;
use worktrees::*;

pub(crate) fn seeded(cases: &mut crate::Cases) {
    seeded_first_layer_cases(cases);
}

mod records;
mod layers;
mod changes;

pub(crate) fn cases(cases: &mut crate::Cases) {
    records::cases(cases);
    layers::cases(cases);
    changes::cases(cases);
}
