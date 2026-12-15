use extract_preparse_pointers::{cfnptr_scan_files, CfnptrFileIn};
use kernel::cfnptr::StructExtent;

const TABLE_H: &str = "#include \"cmds.def\"\n\
typedef int cmdProc(int a);\n\
typedef void (*hook_fn)(int);\n\
#define TBL_STRUCT redisCmd\n\
struct redisCmd { const char *name; cmdProc *proc; int (*fn)(int argc), *alt; };\n\
static struct redisCmd tbl[] = { { \"get\", getCmd } };\n\
int dispatch(struct client *c, int a) { c->cur->proc(a); h->func = found->fn; return tbl[a].fn(a); }\n";

fn table_h_in() -> CfnptrFileIn {
    CfnptrFileIn {
        text: TABLE_H.to_string(),
        structs: vec![
            StructExtent { id: "struct:redisCmd".into(), start_line: 5, end_line: 5 },
            StructExtent { id: "struct:never".into(), start_line: 0, end_line: 0 },
        ],
    }
}

#[test]
fn each_file_gives_the_kernels_facts_in_input_order() {
    let second = CfnptrFileIn { text: "#include \"next.h\"\n".into(), structs: vec![] };
    let empty = CfnptrFileIn { text: String::new(), structs: vec![] };
    let out = cfnptr_scan_files(vec![table_h_in(), second, empty]);
    assert_eq!(out.len(), 3);
    assert_eq!(out[0].includes, ["cmds.def"]);
    assert_eq!(out[1].includes, ["next.h"]);
    assert!(out[1].structs.is_empty());
    assert!(out[2].includes.is_empty() && out[2].structs.is_empty());
}

#[test]
fn the_facts_carry_what_the_sweep_finds() {
    let facts = cfnptr_scan_files(vec![table_h_in()]).remove(0);
    assert_eq!(facts.fn_ptr_typedefs, vec!["hook_fn"]);
    assert_eq!(facts.fn_type_typedefs, vec!["cmdProc"]);
    assert_eq!(facts.includes, vec!["cmds.def"]);
    assert!(facts.alias_names.contains(&"TBL_STRUCT".to_string()));
    assert!(facts.dispatch_fields.contains(&"proc".to_string()));
    assert!(facts.d_pairs.contains(&"func\0fn".to_string()));
    assert_eq!(facts.structs.len(), 2);
    let parsed = &facts.structs[0];
    assert_eq!((parsed.id.as_str(), parsed.parsed), ("struct:redisCmd", true));
    let names: Vec<&str> = parsed.fields.iter().map(|f| f.name.as_str()).collect();
    assert_eq!(names, vec!["name", "proc", "fn", "alt"]);
    let indexes: Vec<u32> = parsed.fields.iter().map(|f| f.index).collect();
    assert_eq!(indexes, vec![0, 1, 2, 3]);
    assert!(parsed.fields[2].ptr, "a (*fn)(...) declarator is a function pointer");
    assert!(!facts.structs[1].parsed, "a zero start line never parses");
    assert!(facts.structs[1].fields.is_empty());
}

#[test]
fn no_files_give_no_facts() {
    assert!(cfnptr_scan_files(Vec::new()).is_empty());
}
