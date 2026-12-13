//! One tool's answers to the whole query set and scenario set.
use std::collections::BTreeMap;

use crate::answer_key::AnswerKey;

/// Answer text by answer name. A sorted map, so a set walks in key order and a comparison of two sets reports in
/// that order.
pub type AnswerSet = BTreeMap<AnswerKey, String>;
