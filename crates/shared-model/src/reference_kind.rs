//! `ReferenceKind`: what an unresolved reference stands for (CodeGraph's `EdgeKind | 'function_ref'`).

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::edge_kind::EdgeKind;

/// The kind an unresolved reference carries. `FunctionRef` is internal only: a function name used as a value (a
/// callback registration). It never becomes an edge kind; resolution maps it to a `references` edge that targets a
/// function, a method (not in every language) or, in Python, a class.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReferenceKind {
    /// The reference will become an edge of this kind.
    Edge(EdgeKind),
    /// A function used as a value (`function_ref`).
    FunctionRef,
}

const FUNCTION_REF: &str = "function_ref";

impl ReferenceKind {
    /// The text form: an edge kind's text, or `function_ref`.
    pub fn as_str(self) -> &'static str {
        match self {
            ReferenceKind::Edge(kind) => kind.as_str(),
            ReferenceKind::FunctionRef => FUNCTION_REF,
        }
    }
}

impl From<EdgeKind> for ReferenceKind {
    fn from(kind: EdgeKind) -> Self {
        ReferenceKind::Edge(kind)
    }
}

impl fmt::Display for ReferenceKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for ReferenceKind {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        if text == FUNCTION_REF {
            return Ok(ReferenceKind::FunctionRef);
        }
        text.parse::<EdgeKind>()
            .map(ReferenceKind::Edge)
            .map_err(|_| format!("unknown ReferenceKind: {text}"))
    }
}

impl Serialize for ReferenceKind {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for ReferenceKind {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = <std::borrow::Cow<'de, str>>::deserialize(deserializer)?;
        text.parse().map_err(serde::de::Error::custom)
    }
}
