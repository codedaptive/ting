// codechi:test zut
use super::python_reads::python_reads;

#[test]
fn python_reads_cases() {
    for (text, expected) in [
        ("from os import (path,\n getenvb)\nx = getenvb", true),
        ("from os import environ as other\nenviron", false),
        ("from os import getenv\nx.getenv(k)", false),
        ("x.os.environ", false),
        ("f'{os.getenv(k)}'", true),
    ] {
        assert_eq!(python_reads(text), expected, "{text:?}");
    }
}
