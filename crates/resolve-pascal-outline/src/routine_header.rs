//! `RoutineHeader`: a line of a Pascal file where a routine's code starts or the unit's resumes.

/// One header line (pascal-scope.ts:643): a routine header (`routine`), with the class its name qualifies
/// (`TFoo::TInner` for `procedure TFoo.TInner.Bar;`, none for a free routine), or the line where the unit's own code
/// resumes (`end;` at column 0, `initialization`, `finalization`), which names no class.
#[derive(Debug, Clone, PartialEq)]
pub struct RoutineHeader {
    pub line: u32,
    pub class_qn: Option<String>,
    pub routine: bool,
}
