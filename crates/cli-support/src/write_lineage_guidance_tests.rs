// codechi:test zut
use super::write_lineage_guidance;

#[test]
fn zut_write_lineage_guidance() {
    for (json, expected) in [
        (false, "Reduce the depth\n"),
        (true, "{\"message\":\"Reduce the depth\"}\n"),
    ] {
        let mut out = Vec::new();
        let code = write_lineage_guidance("Reduce the depth", json, &mut out).unwrap();
        assert_eq!((code, out.as_slice()), (1, expected.as_bytes()), "json={json}");
    }
}
