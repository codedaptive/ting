use super::GlobNode;
use super::fast_glob;
use super::parse_glob;
use super::token_fastpath;
use super::evaluate_glob;
use super::GlobState;

#[derive(Debug)]
pub struct CargoGlob {
    pub(super) pattern: String,
    pub(super) node: GlobNode,
    pub(super) captures: usize,
    pub(super) negated: bool,
}

impl CargoGlob {
    pub fn new(pattern: &str) -> Result<CargoGlob, CargoGlobError> {
        let units = pattern.encode_utf16().count();
        // Picomatch 4.0.7 rejects patterns over MAX_LENGTH (65536); JavaScript string.length counts UTF-16 units
        // and thus counts surrogate pairs twice (lib/parse.js 364–369).
        if units > 65536 {
            return Err(CargoGlobError::TooLong { units });
        }
        if pattern.is_empty() {
            // lib/picomatch.js 58–60 rejects empty input. The crate-map's extractQuotedValues filters it out.
            return Err(CargoGlobError::Throws {
                reason: "Expected a non-empty string".into(),
            });
        }
        let normalized = match pattern {
            "***" => "*",
            "**/**" | "**/**/**" => "**",
            _ => pattern,
        };
        let input: Vec<_> = normalized
            .strip_prefix("./")
            .unwrap_or(normalized)
            .encode_utf16()
            .collect();
        let mut begin = 0;
        while input.get(begin) == Some(&33) && input.get(begin + 1) != Some(&40) {
            begin += 1;
        }
        let mut captures = 0;
        let token_fastpath = token_fastpath(&input);
        let fast = fast_glob(normalized);
        let is_fast = fast.is_some();
        let mut nodes = vec![match fast {
            Some(node) => node,
            None => parse_glob(&input[begin..], &mut captures, 0, false, token_fastpath)?,
        }];
        if !is_fast && !token_fastpath && optional_slash(&input) {
            nodes.push(GlobNode::Repeat {
                body: Box::new(GlobNode::Literal(vec![47])),
                minimum: 0,
                once: true,
            });
        }
        nodes.push(GlobNode::End);
        let node = GlobNode::Sequence(nodes);
        Ok(Self {
            pattern: pattern.to_owned(),
            node,
            captures,
            negated: begin % 2 == 1,
        })
    }
}

fn optional_slash(input: &[u16]) -> bool {
    matches!(input.last(), Some(42 | 93))
        && input[..input.len().saturating_sub(1)]
            .iter()
            .rev()
            .take_while(|u| **u == 92)
            .count()
            % 2
            == 0
}

impl CargoGlob {
    pub fn is_match(&self, path: &str) -> bool {
        if path.is_empty() {
            return false;
        }
        // picomatch.test checks exact equality even when its generated regex cannot match.
        if self.pattern == path {
            return true;
        }
        let path: Vec<_> = path.encode_utf16().collect();
        let matched = !evaluate_glob(
            &self.node,
            &path,
            GlobState {
                position: 0,
                captures: vec![None; self.captures],
            },
        )
        .is_empty();
        if self.negated {
            !matched && !path.iter().any(|u| matches!(u, 10 | 13 | 0x2028 | 0x2029))
        } else {
            matched
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CargoGlobError {
    TooLong { units: usize },
    Throws { reason: String },
}
