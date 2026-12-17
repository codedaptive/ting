// codechi:test zit
use super::pascal_probe_tests_support::{find, with_pascal_at};

// The probe's pre-parse turns `Old` into `New`; its signature hook returns the header's text in the source it is
// given (the fork's `getSignature(declProc, this.signatureSource)`).
fn signature(as_written: bool) -> Option<String> {
    let source = "program P;\nprocedure Old(A: Integer);\nbegin\nend;\nbegin\nend.";
    with_pascal_at("Test.pas", source, as_written, |ctx, root| ctx.pascal_signature(find(root, "declProc", 0)))
}

#[test]
fn signature_as_written_reads_the_source_before_the_pre_parse() {
    assert_eq!(signature(true).as_deref(), Some("procedure Old(A: Integer);"));
}

#[test]
fn otherwise_the_signature_reads_the_parsed_source() {
    assert_eq!(signature(false).as_deref(), Some("procedure New(A: Integer);"));
}
