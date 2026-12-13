use super::NestedIntervals;
use std::collections::{HashMap, HashSet};

/// The braces and namespaces of a C++ text, as `scan_cpp_brace_scopes` read them (`CppBraceScopes::new` builds
/// one). Offsets are UTF-16 offsets.
#[derive(Debug, Clone, PartialEq)]
pub struct CppBraceScopes {
    /// Each `{` offset's first `}`.
    pub(super) closes: HashMap<usize, usize>,
    /// The named namespaces' braces, each with its name as written.
    pub(crate) namespaces: NestedIntervals<String>,
    /// Every brace pair that nests, each with whether it opens a namespace.
    pub(crate) scopes: NestedIntervals<bool>,
    /// The offset each line starts at.
    pub(crate) line_starts: Vec<usize>,
}

impl CppBraceScopes {
    /// Whether `offset` is at namespace scope: every brace around it opens a namespace, named or not, and none a
    /// class, a function or a linkage block.
    pub fn at_namespace_scope(&self, offset: usize) -> bool {
        self.scopes.at(offset).iter().all(|&is_namespace| is_namespace)
    }

    /// The closing brace for a recovered class body, in UTF-16 units.
    pub fn close_of(&self, open: usize) -> Option<usize> {
        self.closes.get(&open).copied()
    }

    /// The named namespaces whose braces hold `offset`, outermost first, as written (`a::b`).
    pub fn namespaces_at(&self, offset: usize) -> Vec<String> {
        self.namespaces.at(offset)
    }

    /// The scopes of `view` (the text scanned), from each `{` offset's first `}` (`closes`), the named namespaces'
    /// `{` offsets with their names as written (`named`), and the `{` offsets of every namespace, named or not. The
    /// intervals are added by opening offset; one that crosses another is left out, as in the fork.
    pub(crate) fn new(
        view: &[u8],
        closes: HashMap<usize, usize>,
        mut named: Vec<(usize, String)>,
        namespace_braces: &HashSet<usize>,
    ) -> Self {
        named.sort_by_key(|n| n.0);
        let mut namespaces = NestedIntervals::new();
        for (brace, name) in named {
            if let Some(&close) = closes.get(&brace) {
                namespaces.add(brace, close, name);
            }
        }
        let mut braces: Vec<(usize, usize)> = closes.iter().map(|(&o, &c)| (o, c)).collect();
        braces.sort_unstable();
        let mut scopes = NestedIntervals::new();
        for (brace, close) in braces {
            scopes.add(brace, close, namespace_braces.contains(&brace));
        }
        let mut line_starts = vec![0];
        line_starts.extend(view.iter().enumerate().filter(|(_, &b)| b == b'\n').map(|(k, _)| k + 1));
        Self {
            closes,
            namespaces,
            scopes,
            line_starts,
        }
    }

    /// The 1-based line and the 0-based UTF-16 column of `offset`.
    pub fn position_of(&self, offset: usize) -> (u32, u32) {
        let line = self.line_starts.partition_point(|&s| s <= offset).saturating_sub(1);
        let start = self.line_starts.get(line).copied().unwrap_or(0);
        (line as u32 + 1, offset.saturating_sub(start) as u32)
    }
}
