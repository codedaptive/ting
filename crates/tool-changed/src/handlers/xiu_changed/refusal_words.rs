use ::builder::RefusalReason;

pub fn refusal_words(reason: RefusalReason) -> &'static str {
    match reason {
        RefusalReason::OutsideRoot => "This path is outside the project's folder.",
        RefusalReason::NotIndexable => "Ting does not index this kind of file.",
        RefusalReason::Ignored => "The project's ignore rules leave this path out of the index.",
        RefusalReason::NotRead => "not read",
    }
}
