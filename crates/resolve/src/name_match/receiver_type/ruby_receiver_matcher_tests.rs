// codechi:test zut
//! Ruby receiver declarations, before type normalization. Expected values from fork name-matcher.ts:22868-22871.

use super::ruby_receiver_matcher::ruby_receiver_matcher;

#[test]
fn ruby_receiver_matcher_reads_a_constructed_local() {
    for (receiver, line, expected) in [
        ("lg", "lg = Logger.new", vec!["Logger"]),
        ("test_server", "  test_server = SSLTestServer.new(rsa_key: key)", vec!["SSLTestServer"]),
        ("http", "http = Net::HTTP.new(host, port)", vec!["Net::HTTP"]),
        ("lg", "lg = Logger.newer", vec![]),
        ("lg", "lg == Logger.new", vec![]),
        ("lg", "xlg = Logger.new", vec![]),
        ("lg", "lg = logger.new", vec![]),
        ("lg", "lg = Logger.create", vec![]),
    ] {
        assert_eq!(ruby_receiver_matcher(receiver).unwrap()(line), expected, "{line}");
    }
}
