// codechi:test zut
use super::test_support::{named, run};
use ::shared::NodeKind;

#[test]
fn struct_members_are_fields_under_the_struct() {
    let result = run("contract C { struct UserInfo { uint256 balance; uint256 lastDeposit; } }");
    assert_eq!(named(&result, NodeKind::Struct, "UserInfo").qualified_name, "C::UserInfo");
    assert_eq!(named(&result, NodeKind::Field, "balance").qualified_name, "C::UserInfo::balance");
    assert_eq!(named(&result, NodeKind::Field, "lastDeposit").qualified_name, "C::UserInfo::lastDeposit");
}

#[test]
fn enum_values_are_members_under_the_enum() {
    let result = run("contract C { enum Status { Active, Frozen } }");
    assert_eq!(named(&result, NodeKind::Enum, "Status").qualified_name, "C::Status");
    assert_eq!(named(&result, NodeKind::EnumMember, "Active").qualified_name, "C::Status::Active");
    assert_eq!(named(&result, NodeKind::EnumMember, "Frozen").qualified_name, "C::Status::Frozen");
}

#[test]
fn the_name_is_not_walked_as_a_member() {
    let result = run("enum Status { Active }");
    let names: Vec<_> = result.nodes.iter().filter(|n| n.kind != NodeKind::File).map(|n| n.name.as_str()).collect();
    assert_eq!(names, ["Status", "Active"]);
}
