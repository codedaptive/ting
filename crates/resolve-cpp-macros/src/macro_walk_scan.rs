//! `MacroWalk::scan`.

use crate::macro_directive_event::MacroDirectiveEvent;
use crate::macro_truth::MacroTruth;
use crate::macro_walk::MacroWalk;
use crate::macro_walk_visit::MacroWalkVisit;

impl MacroWalk<'_> {
    /// Reads `file`'s directives under the `inherited` truth, its includes recursively; an included file's events
    /// take the root-file line of the `#include` (`include_line`) (fork `scan`, cpp-macro-visibility.ts:319-401).
    /// Nothing is read under a false truth, in a file a certain `#pragma once` closed, past the cutoff, in a file
    /// already on the recursion stack (it is cut), or in a visit that repeats one which changed nothing.
    pub(crate) fn scan(&mut self, file: &str, inherited: Option<bool>, include_line: Option<u32>) {
        if inherited == Some(false) || self.once.get(file) == Some(&Some(true)) || self.cutoff.is_some() {
            return;
        }
        if self.scanning.contains(file) {
            self.cuts.push(file.to_owned());
            return;
        }
        if self.repeats(file, inherited) {
            return;
        }
        let start = self.version;
        let first_cut = self.cuts.len();
        self.scanning.insert(file.to_owned());
        let mut active = inherited;
        let mut frames = Vec::new();
        let events = self.memo.summary(file, self.ctx);
        for ev in events.iter() {
            let (MacroDirectiveEvent::Definition { line, .. }
            | MacroDirectiveEvent::Include { line, .. }
            | MacroDirectiveEvent::Branch { line, .. }
            | MacroDirectiveEvent::Once { line }) = ev;
            let line = include_line.unwrap_or(*line);
            if self.cutoff.is_none() {
                self.budget -= 1;
                if self.budget < 0 {
                    self.cutoff = Some(line);
                }
            }
            if self.cutoff.is_some() {
                break;
            }
            match ev {
                MacroDirectiveEvent::Branch { op, expression, guard, .. } => {
                    active = self.branch(op, expression, *guard, active, inherited, &mut frames);
                }
                _ if active == Some(false) => {}
                MacroDirectiveEvent::Once { .. } => self.close_once(file, active),
                MacroDirectiveEvent::Include { quoted, spec, .. } => {
                    let target = self.memo.include(file, *quoted, spec, self.language, self.ctx, self.imports);
                    if let Some(target) = target {
                        self.scan(&target, active, Some(line));
                    }
                }
                MacroDirectiveEvent::Definition { .. } => self.define(ev, active, line),
            }
        }
        self.scanning.remove(file);
        let mut own: Vec<String> = Vec::new();
        for cut in self.cuts.drain(first_cut..) {
            if !own.contains(&cut) {
                own.push(cut);
            }
        }
        self.cuts.extend(own.iter().cloned());
        let end = self.version;
        self.visits.insert(file.to_owned(), MacroWalkVisit { inherited, start, end, cuts: own });
    }

    /// Whether entering `file` with `inherited` repeats its last visit, which changed nothing and ended at the current
    /// version with every file it cut still on the stack; that visit's cuts are cut again.
    fn repeats(&mut self, file: &str, inherited: Option<bool>) -> bool {
        let Some(seen) = self.visits.get(file) else {
            return false;
        };
        let repeat = seen.inherited == inherited
            && seen.start == seen.end
            && seen.end == self.version
            && seen.cuts.iter().all(|c| self.scanning.contains(c));
        if repeat {
            self.cuts.extend(seen.cuts.iter().cloned());
        }
        repeat
    }

    /// A `#pragma once` in `file` under `active`: the file is closed as far as the truth is known.
    fn close_once(&mut self, file: &str, active: Option<bool>) {
        let prior = Some(self.once.get(file).copied().flatten().unwrap_or(false));
        let next = MacroTruth::or(prior, active);
        if next != prior {
            self.version += 1;
        }
        self.once.insert(file.to_owned(), next);
    }
}
