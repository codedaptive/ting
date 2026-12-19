use regex::{Match, Regex};

pub(crate) fn code_matches<'a>(
    text: &'a str,
    masked: &'a str,
    pattern: &'a Option<Regex>,
) -> impl Iterator<Item = Match<'a>> {
    pattern
        .iter()
        .flat_map(move |re| re.find_iter(text))
        .filter(move |m| masked[m.range()] == text[m.range()])
}
