//! `cpp_receiver_declaration`: where a C++ call's one-name receiver is declared, read back from the call.

use resolve_cpp_templates::CppBaseMemo;
use resolve_cpp_overloads::cpp_code_lines;
use crate::cpp_data_member::cpp_data_member;
use resolve_cpp_overloads::cpp_declarator_type;
use crate::cpp_member_owner::cpp_member_owner;
use crate::cpp_receiver_decl::CppReceiverDecl;
use resolve_call_syntax::is_cpp_word_char;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::{Node, NodeKind};

/// An `auto` declaration's initializer: the text after the first `=` behind the word `receiver` on `line`, up to
/// `;`, trimmed (fork `cppAutoInitializer`, name-matcher.ts:20539-20543). None with no `=` there: `for (auto &x : xs)`.
fn auto_initializer(line: &str, receiver: &str) -> Option<String> {
    let end = line
        .match_indices(receiver)
        .map(|(at, _)| at + receiver.len())
        .find(|&end| !line[..end - receiver.len()].ends_with(is_cpp_word_char) && !line[end..].starts_with(is_cpp_word_char))?;
    let rest = &line[end..];
    let value = &rest[rest.find('=')? + 1..];
    Some(value.split_once(';').map_or(value, |(before, _)| before).trim().to_owned())
}

/// The data member `receiver` of the class `caller`'s body is in (fork `cppMemberReceiverType`'s lookup,
/// name-matcher.ts:20269-20273).
fn member(receiver: &str, caller: &Node, ctx: &dyn ResolutionContext, bases: &CppBaseMemo) -> Option<CppReceiverDecl> {
    cpp_data_member(&cpp_member_owner(caller, ctx)?, receiver, ctx, bases)
}

/// The declaration of `receiver`, the one-name receiver of the C++ call `r`, read from the comment-blanked lines of
/// `r`'s file from the call's line upward (fork `inferCppReceiverType`, name-matcher.ts:20246-20380). The first line
/// that declares it gives its type; an `auto` one also its initializer, and with none (`for (auto &x : xs)`) the
/// declaration is unreadable: None. When the scan passes above the first line of the calling method or function (a
/// "member caller", in `r`'s file), or reaches the top of the file inside it, the data member of the caller's class
/// is looked up first (`cpp_data_member`). The holder is the caller; the scope its qualified name, `""` for a file
/// caller; `callers` holds for a line of a member caller from its first line to the call (fork
/// `isCppCallersDeclaration`, :18121-18136). None without a caller node or when nothing declares it. The fork's
/// header scan (`.cpp` to `.h`), structured bindings, declarations begun on earlier lines, string-literal blanking
/// and typing an `auto` initializer are not ported here.
pub(crate) fn cpp_receiver_declaration(
    receiver: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    bases: &CppBaseMemo,
) -> Option<CppReceiverDecl> {
    let caller = ctx.get_node_by_id(&r.from_node_id)?;
    let lines = cpp_code_lines(&r.file_path, ctx)?;
    let member_caller =
        caller.file_path == r.file_path && matches!(caller.kind, NodeKind::Method | NodeKind::Function);
    let first = caller.start_line as usize;
    let call = r.line as usize;
    let mut member_looked = !member_caller;
    // Line 0 stands for "above the file's first line", where a caller starting on line 1 still has its member look.
    for at in (0..=call.min(lines.len())).rev() {
        if !member_looked && at < first {
            member_looked = true;
            if let Some(found) = member(receiver, &caller, ctx, bases) {
                return Some(found);
            }
        }
        let Some((written, pointer)) = at.checked_sub(1).and_then(|i| cpp_declarator_type(&lines[i], receiver)) else {
            continue;
        };
        let initializer = match written.as_str() {
            "auto" => Some(auto_initializer(&lines[at - 1], receiver)?),
            _ => None,
        };
        let scope = match caller.kind {
            NodeKind::File => String::new(),
            _ => caller.qualified_name.clone(),
        };
        return Some(CppReceiverDecl {
            written,
            pointer,
            scope,
            holder_id: caller.id,
            initializer,
            callers: member_caller && (first..=call).contains(&at),
        });
    }
    None
}
