//! `SymbolsInAnswer::to_json`: the A2 answer as its JSON object.

use crate::symbol_answer::SymbolAnswer;
use crate::symbols_in_answer::SymbolsInAnswer;
use ::serde_json::{Map, Value};

impl SymbolsInAnswer {
    /// An object keyed, in order, file, hash, stale (only when true), not_indexed (only when present), symbols. Each
    /// symbol is keyed id, name, kind, start_line, end_line, start_byte, end_byte, the lines and byte offsets each
    /// left out when absent; it carries no file, hash, stale or source, since the file-level keys cover them.
    pub fn to_json(&self) -> Value {
        let mut object = Map::new();
        object.insert("file".into(), self.file.clone().into());
        object.insert("hash".into(), self.hash.clone().into());
        if self.stale {
            object.insert("stale".into(), true.into());
        }
        if let Some(not_indexed) = &self.not_indexed {
            object.insert("not_indexed".into(), not_indexed.clone().into());
        }
        object.insert("symbols".into(), self.symbols.iter().map(symbol_entry).collect::<Vec<_>>().into());
        Value::Object(object)
    }
}

fn symbol_entry(symbol: &SymbolAnswer) -> Value {
    let mut entry = Map::new();
    entry.insert("id".into(), symbol.id.clone().into());
    entry.insert("name".into(), symbol.name.clone().into());
    entry.insert("kind".into(), symbol.kind.clone().into());
    if let Some(start_line) = symbol.start_line {
        entry.insert("start_line".into(), start_line.into());
    }
    if let Some(end_line) = symbol.end_line {
        entry.insert("end_line".into(), end_line.into());
    }
    if let Some(start_byte) = symbol.start_byte {
        entry.insert("start_byte".into(), start_byte.into());
    }
    if let Some(end_byte) = symbol.end_byte {
        entry.insert("end_byte".into(), end_byte.into());
    }
    Value::Object(entry)
}
