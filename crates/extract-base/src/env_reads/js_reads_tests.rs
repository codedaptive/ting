// codechi:test zut
use super::js_reads::js_reads;

#[test]
fn js_reads_cases() {
    for (text, expected) in [
        ("const { env } = require('process'); env.X", true),
        ("import { a, env } from 'bun'; env.X", true),
        ("import { env as x } from 'process'; env.X", false),
        ("import { env } from 'process'; x.env", false),
        ("globalThis.process . env", true),
    ] {
        assert_eq!(js_reads(text), expected, "{text:?}");
    }
}
