//! Extract applicable frameworks in detection order, preserving reference identity.
//! Unwinding panics from `extract` are recorded so other frameworks can contribute.
//! Aborting panics are not caught, and the panic hook still runs.

use crate::applicable_frameworks::applicable_frameworks;
use resolve_framework_api::{FrameworkExtractionResult, FrameworkResolver};
use ::shared_model::Language;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::Arc;

pub fn extract_frameworks(
    file: &str,
    content: &str,
    language: Language,
    detected: &[Arc<dyn FrameworkResolver>],
) -> FrameworkExtractionResult {
    let mut result = FrameworkExtractionResult::default();
    for framework in applicable_frameworks(detected, language) {
        match catch_unwind(AssertUnwindSafe(|| framework.extract(file, content))) {
            Ok(extracted) => {
                result.nodes.extend(extracted.nodes);
                result.references.extend(extracted.references);
            }
            Err(payload) => result.failures.push((
                framework.name().to_string(),
                payload
                    .downcast_ref::<&str>()
                    .map(|message| (*message).to_string())
                    .or_else(|| payload.downcast_ref::<String>().cloned())
                    .unwrap_or_else(|| "panic".to_string()),
            )),
        }
    }
    result
}
