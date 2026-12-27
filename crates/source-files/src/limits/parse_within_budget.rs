use std::time::{Duration, Instant};

use tree_sitter::{Parser, Tree};

use super::parse_until_stopped;

pub fn parse_within_budget(parser: &mut Parser, source: &str, budget: Duration) -> Option<Tree> {
    let deadline = Instant::now() + budget;
    parse_until_stopped(parser, source, || Instant::now() > deadline)
}
