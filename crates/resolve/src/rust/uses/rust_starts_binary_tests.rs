// codechi:test zut
use super::rust_starts_binary::rust_starts_binary;

// fork 4fdda779 name-matcher.ts:9856
#[test]
fn zut_top_level_main_forms_start_a_binary() {
    for text in ["fn main() {}", "pub fn main () {}", "async fn main() {}", "pub async fn main() {}", "use x;\nfn main() {}", "  #![no_main]"] {
        assert!(rust_starts_binary(text), "{text}");
    }
}

// fork 4fdda779 name-matcher.ts:9856
#[test]
fn zut_indented_or_other_functions_do_not() {
    for text in ["    fn main() {}", "fn mainly() {}", "fn not_main() {}", "#![no_std]", ""] {
        assert!(!rust_starts_binary(text), "{text}");
    }
}
