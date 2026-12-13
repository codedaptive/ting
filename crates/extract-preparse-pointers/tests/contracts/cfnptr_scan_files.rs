use extract_preparse_pointers::{cfnptr_scan_files, CfnptrFacts, CfnptrField, CfnptrFileIn, CfnptrStructIn, CfnptrStructOut};
use ::kernel::cfnptr::scan_file;
use ::kernel::cfnptr::StructExtent;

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
            CfnptrStructIn { id: "struct:redisCmd".into(), start_line: 5, end_line: 5 },
            CfnptrStructIn { id: "struct:never".into(), start_line: 0, end_line: 0 },
        ],
    }
}

/// The kernel's facts for the same input, carried field for field into the public types.
fn expected(text: &str, structs: &[CfnptrStructIn]) -> CfnptrFacts {
    let extents: Vec<StructExtent> =
        structs.iter().map(|s| StructExtent { id: s.id.clone(), start_line: s.start_line, end_line: s.end_line }).collect();
    let f = scan_file(text, &extents);
    CfnptrFacts {
        fn_ptr_typedefs: f.fn_ptr_typedefs,
        fn_type_typedefs: f.fn_type_typedefs,
        structs: f
            .structs
            .into_iter()
            .map(|s| CfnptrStructOut {
                id: s.id,
                parsed: s.parsed,
                fields: s.fields.into_iter().map(|x| CfnptrField { name: x.name, index: x.index, ptr: x.ptr, ty: x.ty }).collect(),
            })
            .collect(),
        inline_ptr: f.inline_ptr,
        inline_types: f.inline_types,
        inline_tags: f.inline_tags,
        init_tokens: f.init_tokens,
        array_elems: f.array_elems,
        alias_names: f.alias_names,
        d_pairs: f.d_pairs,
        dispatch_fields: f.dispatch_fields,
        array_dispatch_names: f.array_dispatch_names,
        includes: f.includes,
    }
}

#[test]
fn each_file_gives_the_kernels_facts_in_input_order() {
    let second = CfnptrFileIn { text: "static int nop(int x) { return x; }\n".into(), structs: vec![] };
    let out = cfnptr_scan_files(vec![table_h_in(), second.clone()]);
    assert_eq!(out.len(), 2);
    assert_eq!(out[0], expected(TABLE_H, &table_h_in().structs));
    assert_eq!(out[1], expected(&second.text, &[]));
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
