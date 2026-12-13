//! `go_std_method_name`: is a name one of the methods Go's standard types and interfaces carry?

/// The fork's `GO_STD_METHODS` (name-matcher.ts:7647-7657): methods of `fmt.Stringer`, `error`,
/// `http.ResponseWriter`, the `sync` locks, `reflect` and `time`. Names a project type often carries itself (`Get`,
/// `Set`, `Close`, `Value`, `Next`) are left out. A call of one on a plain variable says nothing of its type, so the
/// receiver's declaration decides it (`go_typed_receiver_call`), and a guess by the method's name needs the receiver
/// to name the owner (`method_name_strategy`). Read by those steps and `match_go_stdlib_named_local_call`:
/// `is_std_method_name`, which the tools crates call, does not answer for Go.
pub fn go_std_method_name(name: &str) -> bool {
    matches!(
        name,
        "String" | "Error" | "Unwrap" | "Is" | "As" | "Header" | "WriteHeader" | "WriteString" | "Lock" | "Unlock"
            | "RLock" | "RUnlock" | "Err" | "Deadline" | "Int" | "Bool" | "Float64" | "Int64" | "Uint64" | "Bytes"
            | "Len" | "Cap" | "Seconds" | "Unix" | "Before" | "After" | "Equal" | "IsNil" | "IsValid" | "Elem"
            | "NumField" | "Interface" | "Kind"
    )
}
