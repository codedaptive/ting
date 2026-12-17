// codechi:test rit
use super::forward_prompt_hook::forward_prompt_hook;
use cli_support::ASCII_GLYPHS;
use std::io::{self, Read};
use std::path::Path;

struct PanicReader;
impl Read for PanicReader {
    fn read(&mut self, _: &mut [u8]) -> io::Result<usize> { panic!("input was read") }
}

/// What `forward_prompt_hook` writes for `input` under `env`: exit code and out.
fn forward(input: &mut dyn Read, env: &dyn Fn(&str) -> Option<String>) -> (i32, String) {
    let mut out = Vec::new();
    let code = forward_prompt_hook(Path::new("/work"), input, env, &ASCII_GLYPHS, &mut out);
    (code, String::from_utf8(out).unwrap())
}
#[test]
fn zut_both_kill_switches_end_with_0_without_reading_input() {
    for (key, value) in [("CCTING_NO_PROMPT_HOOK", "1"), ("CCTING_PROMPT_HOOK", "0")] {
        assert_eq!(forward(&mut PanicReader, &|name| (name == key).then(|| value.into())), (0, String::new()), "{key}");
    }
}
