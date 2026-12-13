//! In-memory framework fixtures for registry and extraction tests.

use resolve_framework_api::{FrameworkExtractionResult, FrameworkResolver};
use ::resolve_base_model::context::ResolutionContext;
use resolve_scope_data::RustMemo;
use ::resolve_base_model::types::ResolvedRef;
use ::resolve_base_model::types::UnresolvedRef;
use ::shared_model::Language;
use ::shared_model::Node;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex,
};

pub(crate) struct Stub {
    pub name: &'static str,
    pub languages: Option<Vec<Language>>,
    pub resolving: Option<Vec<Language>>,
    pub detection: Result<bool, String>,
    pub enabled: Arc<AtomicBool>,
    pub answer: Option<ResolvedRef>,
    pub claims: bool,
    pub owns: bool,
    pub nodes: Vec<Node>,
    pub references: Vec<UnresolvedRef>,
    pub log: Arc<Mutex<Vec<String>>>,
}

impl Default for Stub {
    fn default() -> Self {
        Self {
            name: "stub",
            languages: None,
            resolving: None,
            detection: Ok(true),
            enabled: Arc::new(AtomicBool::new(true)),
            answer: None,
            claims: false,
            owns: false,
            nodes: Vec::new(),
            references: Vec::new(),
            log: Arc::default(),
        }
    }
}

impl FrameworkResolver for Stub {
    fn name(&self) -> &str {
        self.name
    }
    fn languages(&self) -> Option<&[Language]> {
        self.languages.as_deref()
    }
    fn resolve_languages(&self) -> Option<&[Language]> {
        self.resolving.as_deref()
    }
    fn detect(&self, _ctx: &dyn ResolutionContext) -> Result<bool, String> {
        self.log.lock().unwrap().push("detect".into());
        self.detection
            .clone()
            .map(|detected| detected && self.enabled.load(Ordering::SeqCst))
    }
    fn resolve(
        &self,
        r: &UnresolvedRef,
        _ctx: &dyn ResolutionContext,
        _rust: &RustMemo,
    ) -> Option<ResolvedRef> {
        self.log
            .lock()
            .unwrap()
            .push(format!("resolve:{}", r.reference_name));
        self.answer.clone().map(|mut found| {
            found.original = r.clone();
            found
        })
    }
    fn claims_reference(&self, _name: &str) -> bool {
        self.claims
    }
    fn owns_reference(&self, _r: &UnresolvedRef, _ctx: &dyn ResolutionContext) -> bool {
        self.owns
    }
    fn extract(&self, _file: &str, _content: &str) -> FrameworkExtractionResult {
        FrameworkExtractionResult {
            nodes: self.nodes.clone(),
            references: self.references.clone(),
            ..Default::default()
        }
    }
    fn clear_caches(&self) {
        self.log.lock().unwrap().push("clear".into());
    }
}
