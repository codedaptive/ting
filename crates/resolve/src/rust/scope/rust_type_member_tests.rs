// codechi:test rit
use super::rust_type_member::rust_type_member;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::rust_project;
use crate::test_support::RustCaller;

const CONTENT: &str = concat!(
    "pub struct Store;\n",
    "impl Store {\n",
    "    pub fn go() {}\n",
    "}\n",
    "pub trait Run {\n",
    "    fn go() {}\n",
    "}\n",
    "impl Run for Store {\n",
    "    fn go() {}\n",
    "}\n",
    "impl Clone for Store {\n",
    "    fn clone(&self) -> Self { Store }\n",
    "}\n",
    "pub struct Twice;\n",
    "pub trait A {\n",
    "    fn hop(&self) {}\n",
    "}\n",
    "pub trait B {\n",
    "    fn hop(&self) {}\n",
    "}\n",
    "impl A for Twice {\n",
    "    fn hop(&self) {}\n",
    "}\n",
    "impl B for Twice {\n",
    "    fn hop(&self) {}\n",
    "}\n",
    "pub enum Value {\n",
    "    Bitmap(u32),\n",
    "}\n",
    "pub type Alias = Store;\n",
);

fn fixture() -> RustCaller {
    RustCaller {
        ctx: rust_project(&[
            ("Cargo.toml", "[package]\nname = \"app\"\n"),
            ("src/lib.rs", "pub mod content;\n"),
            ("src/content.rs", CONTENT),
        ]),
    }
}

/// The line of `ty`'s member `member` in src/content.rs, if `rust_type_member` finds one.
fn member_line(p: &RustCaller, ty: &str, member: &str) -> Option<u32> {
    let memo = RustMemo::default();
    let ty = p.named("src/content.rs", ty);
    rust_type_member(&ty, member, RustCx { ctx: &p.ctx, memo: &memo }).map(|n| n.start_line)
}

// name-matcher.ts:11296-11298: the inherent item wins over a trait impl's of the same name.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn the_inherent_item_wins_over_a_trait_impls() {
    assert_eq!(member_line(&fixture(), "Store", "go"), Some(3));
}

// name-matcher.ts:11297: a trait impl's item is the answer when it is the one item of that name.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_lone_trait_impl_item_is_the_answer() {
    assert_eq!(member_line(&fixture(), "Store", "clone"), Some(12));
}

// name-matcher.ts:11297: two trait impls' items of one name, and no inherent one, name none.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn two_trait_impl_items_of_one_name_are_none() {
    assert_eq!(member_line(&fixture(), "Twice", "hop"), None);
}

// name-matcher.ts:11283: an enum's variant.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn an_enums_variant_is_its_member() {
    assert_eq!(member_line(&fixture(), "Value", "Bitmap"), Some(28));
}

// name-matcher.ts:11291-11292: a trait's own declared method, inside the trait's lines.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_traits_own_method_is_its_member() {
    assert_eq!(member_line(&fixture(), "Run", "go"), Some(6));
}

// name-matcher.ts:11276: a type alias has no members here, and a name no item has is none.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_type_alias_or_an_unknown_name_is_none() {
    let p = fixture();
    assert_eq!(member_line(&p, "Alias", "go"), None);
    assert_eq!(member_line(&p, "Store", "missing"), None);
}
