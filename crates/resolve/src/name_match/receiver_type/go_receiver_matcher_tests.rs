// codechi:test zut
//! Go receiver declarations, before type normalization. Expected values from fork name-matcher.ts:22849-22866.

use super::go_receiver_matcher::go_receiver_matcher;

#[test]
fn zut_go_receiver_matcher() {
    for (receiver, line, expected) in [
        ("lg", "lg := Logger{}", vec!["Logger"]),
        ("lg", "lg := &chi.Mux{}", vec!["chi.Mux"]),
        ("lg", "var lg *Logger", vec!["Logger", "Logger"]),
        ("s", "func (s *server) Get() {", vec!["server"]),
        ("c", "func (c *cache[T]) Get() {", vec!["cache"]),
        ("h", "func handle(h *handler) {", vec!["handler"]),
        ("h", "\th *handler,", vec!["handler"]),
        ("l", "func use(l Logger)", vec!["Logger"]),
        ("l", "func (l Logger) M()", vec!["Logger"]),
        ("v", "return v name", vec![]),
        ("lg", "lg := newLogger()", vec![]),
        ("lg", "xlg := Logger{}", vec![]),
    ] {
        assert_eq!(go_receiver_matcher(receiver).unwrap()(line), expected, "{line}");
    }
}
