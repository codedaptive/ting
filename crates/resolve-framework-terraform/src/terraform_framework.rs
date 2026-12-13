//! The Terraform framework resolver (fork 4fdda779 src/resolution/frameworks/terraform.ts:1-112): directory-scoped
//! resolution of `var.`, `local.`, `module.`, resource and provider references, and the `module.M:` bridges the
//! extractor emits across module boundaries.

use crate::resolve_scoped_module_ref::resolve_scoped_module_ref;
use crate::resolve_terraform::resolve_terraform;
use resolve_framework_api::FrameworkResolver;
use resolve_scope_data::RustMemo;
use ::resolve_base_model::context::ResolutionContext;
use ::resolve_base_model::types::{ResolvedRef, UnresolvedRef};
use ::shared_model::Language;
use regex::Regex;
use std::sync::LazyLock;

/// The extractor's scoped spellings `module.M:file`, `module.M:var.X`, `module.M:output.X` and
/// `module.M:remote-output.X` (terraform.ts:41-42).
static SCOPED_REF: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"^module\.([^.:\s]+):(file$|var\.|output\.|remote-output\.)"));

/// Any `module.M:<child>` (terraform.ts:65): group 1 the module, group 2 the child.
static SCOPED: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"^module\.([^.:\s]+):(.+)$"));

pub struct TerraformFramework;

impl FrameworkResolver for TerraformFramework {
    fn name(&self) -> &str {
        "terraform"
    }
    fn languages(&self) -> Option<&[Language]> {
        Some(&[Language::Terraform])
    }
    // terraform.ts:48-50.
    fn detect(&self, ctx: &dyn ResolutionContext) -> Result<bool, String> {
        Ok(ctx
            .get_all_files()
            .iter()
            .any(|f| f.ends_with(".tf") || f.ends_with(".tfvars") || f.ends_with(".tofu")))
    }
    fn resolve(
        &self,
        r: &UnresolvedRef,
        ctx: &dyn ResolutionContext,
        _rust: &RustMemo,
    ) -> Option<ResolvedRef> {
        if r.language != Language::Terraform {
            return None;
        }
        match SCOPED.as_ref().ok()?.captures(&r.reference_name) {
            Some(scoped) => resolve_scoped_module_ref(r, scoped.get(1)?.as_str(), scoped.get(2)?.as_str(), ctx),
            None => resolve_terraform(r, ctx),
        }
    }
    // terraform.ts:52-56: scoped refs name no declared symbol, so they would not pass the name-exists pre-filter.
    fn claims_reference(&self, name: &str) -> bool {
        SCOPED_REF.as_ref().is_ok_and(|re| re.is_match(name))
    }
    // Fork resolution/index.ts:2061-2077: a Terraform reference the resolver leaves unresolved never reaches the
    // name matcher, which would bind it across module directories.
    fn owns_reference(&self, r: &UnresolvedRef, _ctx: &dyn ResolutionContext) -> bool {
        r.language == Language::Terraform
    }
}
