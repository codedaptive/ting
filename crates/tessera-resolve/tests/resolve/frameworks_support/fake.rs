//! `Fake`: a configurable framework resolver. Its answers, claims, ownership, languages and detection are set by the test,
//! and its detection, cache-clear and resolution calls are recorded in a `Log`, so the driver's order and lifecycle can be read.
//! An answer can carry an edge-kind override, metadata and extra targets (`also_targets`); extraction separately returns
//! configured nodes and references. By default the overrides are absent and the extra targets and extraction are empty.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use serde_json::{Map, Value};
use ::resolve_base_model::context::ResolutionContext;
use ::resolve_framework_api::FrameworkExtractionResult;
use ::resolve_framework_api::FrameworkResolver;
use ::resolve_scope_data::RustMemo;
use ::resolve_base_model::types::AlsoTarget;
use ::resolve_base_model::types::ResolvedBy;
use ::resolve_base_model::types::ResolvedRef;
use ::resolve_base_model::types::UnresolvedRef;
use ::shared_model::EdgeKind;
use ::shared_model::Language;
use ::shared_model::Node;

/// The calls a fake received, in order: `detect`, `clear`, `resolve:<reference name>`.
pub type Log = Arc<Mutex<Vec<String>>>;

pub struct Fake {
    name: String,
    languages: Option<Vec<Language>>,
    resolve_languages: Option<Vec<Language>>,
    detect: Result<bool, String>,
    detect_flag: Option<Arc<AtomicBool>>,
    claims: Vec<String>,
    owns: bool,
    answers: Vec<(String, String, f64)>,
    extracts: Vec<Node>,
    extracted_refs: Vec<UnresolvedRef>,
    edge_kind: Option<EdgeKind>,
    metadata: Option<Map<String, Value>>,
    also: Vec<AlsoTarget>,
    log: Log,
}

impl Fake {
    pub fn new(name: &str) -> Fake {
        Fake {
            name: name.into(),
            languages: None,
            resolve_languages: None,
            detect: Ok(true),
            detect_flag: None,
            claims: Vec::new(),
            owns: false,
            answers: Vec::new(),
            extracts: Vec::new(),
            extracted_refs: Vec::new(),
            edge_kind: None,
            metadata: None,
            also: Vec::new(),
            log: Arc::default(),
        }
    }

    pub fn languages(mut self, languages: &[Language]) -> Fake {
        self.languages = Some(languages.to_vec());
        self
    }

    pub fn resolve_languages(mut self, languages: &[Language]) -> Fake {
        self.resolve_languages = Some(languages.to_vec());
        self
    }

    pub fn detects(mut self, outcome: Result<bool, String>) -> Fake {
        self.detect = outcome;
        self
    }

    /// Detects as the flag says when read: the test changes the flag between two `initialize` calls.
    pub fn detects_when(mut self, flag: Arc<AtomicBool>) -> Fake {
        self.detect_flag = Some(flag);
        self
    }

    pub fn claims(mut self, name: &str) -> Fake {
        self.claims.push(name.into());
        self
    }

    pub fn owns(mut self) -> Fake {
        self.owns = true;
        self
    }

    /// Answers a reference named `reference` with the node `target` (its id) at `confidence`.
    pub fn answers(mut self, reference: &str, target: &str, confidence: f64) -> Fake {
        self.answers
            .push((reference.into(), target.into(), confidence));
        self
    }

    pub fn extracts(mut self, node: Node) -> Fake {
        self.extracts.push(node);
        self
    }

    /// An unresolved reference its extraction makes, returned in the order the extraction gives them.
    pub fn extracts_reference(mut self, reference: UnresolvedRef) -> Fake {
        self.extracted_refs.push(reference);
        self
    }

    /// The edge kind every answer of this fake carries (the framework's override of the reference's kind).
    pub fn edge_kind(mut self, kind: EdgeKind) -> Fake {
        self.edge_kind = Some(kind);
        self
    }

    /// A metadata entry every answer of this fake carries on its primary edge.
    pub fn metadata(mut self, key: &str, value: &str) -> Fake {
        self.metadata
            .get_or_insert_with(Map::new)
            .insert(key.into(), Value::String(value.into()));
        self
    }

    /// An extra target every answer of this fake fans out to, with its own metadata entry `key` = `value`.
    pub fn also_target(mut self, target: &str, key: &str, value: &str) -> Fake {
        let mut metadata = Map::new();
        metadata.insert(key.into(), Value::String(value.into()));
        self.also.push(AlsoTarget {
            target_node_id: target.into(),
            metadata: Some(metadata),
        });
        self
    }

    pub fn logged(mut self, log: Log) -> Fake {
        self.log = log;
        self
    }

    fn record(&self, event: String) {
        if let Ok(mut log) = self.log.lock() {
            log.push(event);
        }
    }
}

impl FrameworkResolver for Fake {
    fn name(&self) -> &str {
        &self.name
    }

    fn languages(&self) -> Option<&[Language]> {
        self.languages.as_deref()
    }

    fn resolve_languages(&self) -> Option<&[Language]> {
        self.resolve_languages.as_deref()
    }

    fn detect(&self, _ctx: &dyn ResolutionContext) -> Result<bool, String> {
        self.record("detect".into());
        match &self.detect_flag {
            Some(flag) => Ok(flag.load(Ordering::SeqCst)),
            None => self.detect.clone(),
        }
    }

    fn resolve(
        &self,
        r: &UnresolvedRef,
        _ctx: &dyn ResolutionContext,
        _rust: &RustMemo,
    ) -> Option<ResolvedRef> {
        self.record(format!("resolve:{}", r.reference_name));
        let (_, target, confidence) = self
            .answers
            .iter()
            .find(|(name, _, _)| *name == r.reference_name)?;
        Some(ResolvedRef {
            original: r.clone(),
            target_node_id: target.clone(),
            confidence: *confidence,
            resolved_by: ResolvedBy::Framework,
            edge_kind: self.edge_kind,
            metadata: self.metadata.clone(),
            by_name: false,
            also_targets: self.also.clone(),
        })
    }

    fn claims_reference(&self, name: &str) -> bool {
        self.claims.iter().any(|c| c == name)
    }

    fn owns_reference(&self, _r: &UnresolvedRef, _ctx: &dyn ResolutionContext) -> bool {
        self.owns
    }

    fn extract(&self, _file: &str, _content: &str) -> FrameworkExtractionResult {
        FrameworkExtractionResult {
            nodes: self.extracts.clone(),
            references: self.extracted_refs.clone(),
            ..Default::default()
        }
    }

    fn clear_caches(&self) {
        self.record("clear".into());
    }
}
