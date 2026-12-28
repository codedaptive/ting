use super::status_facts::StatusFacts;
use super::status_lineage_of_tests::moving_pin;
use ::server_core::projects::StatusLineageRead::{NotRead, Read};

#[test]
fn write_lineage() {
    for (lineage, expected) in [
        (None, ""),
        (Some(Read(vec![])), ""),
        (Some(NotRead), "**Lineage:** not read (no registry, another format, or busy)\n"),
        (Some(moving_pin()), "Graph main: newest 8 at aaaaaaa published; in progress 9 at bbbbbbb publishing; pinned 6 at ccccccc\n"),
    ] {
        let facts = StatusFacts { lineage, ..Default::default() };
        let mut out = Vec::new();
        facts.write_lineage(&mut out).unwrap();
        assert_eq!(String::from_utf8(out).unwrap(), expected, "{:?}", facts.lineage);
    }
}
