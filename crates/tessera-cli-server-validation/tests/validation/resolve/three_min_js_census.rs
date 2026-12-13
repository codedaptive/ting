//! The interface-impl edge census over three.min.js, read from the path in `TESSERA_THREE_MIN_JS`: fork 4fdda779
//! counts 350 interface-impl edges. The test is ignored and run by hand:
//! `make zone-test-one DIR=crates/tessera-cli-server-validation/tests/validation CARGO_TEST_ARGS='three_min_js -- --include-ignored'`.

use super::synth_index::SynthIndex;

// Real 691,648-byte minified JS census, including extraction, resolution and store traversal.
// Fork 4fdda779 census: 350 interface-impl edges.
#[test]
#[ignore]
fn rit_three_min_js_interface_impl_census() {
    let Ok(path) = std::env::var("TESSERA_THREE_MIN_JS") else {
        eprintln!("TESSERA_THREE_MIN_JS unset; skipping census");
        return;
    };
    let source = std::fs::read_to_string(path).unwrap();
    let index = SynthIndex::new(&[("three.min.js", &source)]);
    index.synthesize();
    let count = index.synthesized().iter().filter(|e| e.metadata.as_ref().and_then(|m| m.get("synthesizedBy")).and_then(|v| v.as_str()) == Some("interface-impl")).count();
    eprintln!("three.min.js interface-impl edges: {count}");
    assert_eq!(count, 350);
}
