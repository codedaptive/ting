// codechi:test zut
use super::go_reads::go_reads;

#[test]
fn go_reads_cases() {
    for (text, expected) in [
        ("import (\n. \"os\"\n)\nExpandEnv(x)", true),
        ("import . `syscall`\nEnviron()", true),
        ("import . \"syscall\"\nLookupEnv(x)", false),
        ("import ( /* . \"os\" */ )\nGetenv(k)", false),
        ("import . \"os\"\nx.Getenv(k)", false),
    ] {
        assert_eq!(go_reads(text), expected, "{text:?}");
    }
}
