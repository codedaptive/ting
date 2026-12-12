//! Xiu's A1 `symbol` (one symbol's place, byte span, file hash and source) and A2 `symbols_in`
//! (every symbol of one file): their definitions, their answers, and the tools that serve them (server spec rules
//! 33-36). The symbol lookup, staleness and not-indexed helpers the answers use come from tool-support's
//! `handlers::xiu`. The group reads only tool-support, server-core, graph, repo-state and serde_json.

mod answer_symbol;
mod answer_symbols_in;
mod handle_symbol;
mod handle_symbols_in;
mod symbol_definition;
mod symbol_tool;
mod symbol_tool_call;
mod symbols_in_definition;
mod symbols_in_tool;
mod symbols_in_tool_call;
pub use answer_symbol::answer_symbol;
pub use answer_symbols_in::answer_symbols_in;
pub use handle_symbol::handle_symbol;
pub use handle_symbols_in::handle_symbols_in;
pub use symbol_definition::symbol_definition;
pub use symbol_tool::SymbolTool;
pub use symbols_in_definition::symbols_in_definition;
pub use symbols_in_tool::SymbolsInTool;
#[cfg(test)]
mod integration;
#[cfg(test)]
mod symbol_definition_tests;
#[cfg(test)]
mod symbols_in_definition_tests;
