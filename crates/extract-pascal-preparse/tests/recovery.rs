use extract_pascal_preparse::pre_parse_pascal;

#[test]
fn incomplete_syntax_does_not_consume_following_code() {
    for source in [
        "procedure P([A;] X)",
        "procedure P([A(] X)",
        "procedure P([unfinished",
        "for var i: T do",
        "for var i: T) in L",
        "for var 1 in L",
        "for var X;",
        "A: record X: Byte; end Y",
        "R: record; end;",
        "R: record X: Byte;",
        "T = record X: Byte; end;",
        "<T: record>",
        "property X default 3",
        "X: {$IFDEF U}if A then{$ELSE}B;{$ENDIF}",
        "X: {$IFDEF U}A := 1;{$ELSE}{$ENDIF}",
        "X: {$IF\nU}A := 1;{$ELSE}B := 2;{$ENDIF}",
        "X: {$IFDEF U}A := 1;",
        "procedure P; {$IFDEF A}begin end;{$ELSE}begin end;{$ENDIF}",
        "then {$IFDEF X}A := 1;{$ELSE}A := 2{$ENDIF}",
    ] {
        assert_eq!(pre_parse_pascal(source), source, "{source}");
    }
    assert_eq!(pre_parse_pascal("procedure P([ref] A"), "procedure P(      A");
}

#[test]
fn comments_and_strings_hide_directives_labels_and_declarations() {
    for source in [
        "{ raise; }",
        "(* for var X in L do *)",
        "// property X;",
        "s := 'don''t raise;';",
        "(* unclosed raise;",
        "{ property Foo;",
        "s := 'for var X in L",
        "s := '{$IFDEF A}raise;{$ENDIF}'",
    ] {
        assert_eq!(pre_parse_pascal(source), source);
    }
    let input = "procedure P([X('a)', '😀')] Q: string)";
    let result = pre_parse_pascal(input);
    assert_eq!(result.encode_utf16().count(), input.encode_utf16().count());
    assert!(result.ends_with(" Q: string)") && !result.contains('['));
}

#[test]
fn trailing_labels_and_reraises_are_distinct_from_assembler_labels_and_exceptions() {
    let input = "goto quit; quit :\n end; @z: end; raise; raise else raise E.Create('x');";
    assert_eq!(pre_parse_pascal(input), "goto quit;       \n end; @z: end;      ;       else raise E.Create('x');");
}

#[test]
fn a_conditional_after_then_wraps_an_unterminated_branch_without_stealing_else() {
    let input = "then {$IFDEF X}A := 1{$ELSE}A := 2{$ENDIF} else";
    assert_eq!(pre_parse_pascal(input), "then begin     A := 1;      A := 2end      else");
}
