// codechi:test zut
//! Fork: __tests__/pascal-inc-detection.test.ts at 4fdda779. Where each part of it lives:
//! - :47-121, the detectLanguage cases: in this file, plus detect_language_tests.rs:100-101 (path-only) and
//!   :105-111 (ccting.json override).
//! - :124 and :128, the grammar preload set: not applicable. Tessera links every grammar in and has no preload
//!   step (crates/extract-pascal/src/pascal/pascal_grammar.rs:4-6).
//! - :155, :169 and :201, index and sync: integration tests for sync, kept outside this file.

use super::detect_language;
use ::shared::Language;

fn assert_cases(cases: &[(&str, &str)], expected: Language) {
    for &(path, source) in cases {
        assert_eq!(detect_language(path, Some(source), None, None), expected, "{path}: {source:?}");
    }
}

#[test]
fn reads_a_directive_only_include_as_pascal() {
    assert_cases(
        &[
            (
                "src/defs.inc",
                concat!(
                    "{ Compiler version switches }\n",
                    "{$IFDEF VER150}\n",
                    "  {$DEFINE DELPHI7}\n",
                    "{$ENDIF}\n",
                    "{$IFNDEF FPC}\n",
                    "  {$WARN SYMBOL_PLATFORM OFF}\n",
                    "{$ELSE}\n",
                    "  {$MODE DELPHI}{$H+}\n",
                    "{$ENDIF}\n",
                ),
            ),
            ("src/defs.inc", "{$I other.inc}\n"),
            ("src/defs.inc", "{$R-}\n{$Q-}\n"),
            ("src/DEFS.INC", "{$define FOO}\n"),
            ("lcl/include/control.inc", "{%MainUnit ../controls.pp}\n{ comment }\n"),
        ],
        Language::Pascal,
    );
}

#[test]
fn skips_a_leading_utf8_bom_and_crlf_line_endings() {
    assert_cases(
        &[
            ("defs.inc", "\u{feff}{$IFDEF WIN32}\r\n{$DEFINE X}\r\n{$ENDIF}\r\n"),
            ("defs.inc", "\u{feff}procedure Foo;\r\n"),
        ],
        Language::Pascal,
    );
}

#[test]
fn reads_a_declaration_fragment_as_pascal() {
    assert_cases(
        &[
            (
                "r.inc",
                concat!(
                    "procedure Foo;\n",
                    "begin\n",
                    "  WriteLn('foo');\n",
                    "end;\n",
                    "\n",
                    "function Bar(A: Integer): Integer;\n",
                    "begin\n",
                    "  Result := A + 1;\n",
                    "end;\n",
                ),
            ),
            ("r.inc", "procedure Foo;\nfunction Bar(A: Integer): Integer;\n"),
            ("r.inc", "procedure TForm1.Button1Click(Sender: TObject);\n"),
            ("r.inc", "const\n  X = 1;\n"),
            ("r.inc", "const // ids\n{ Internal functions }\n   fpc_in_lo = 1;\n"),
            ("r.inc", "const Max: Integer = 10;\n"),
            ("r.inc", "type\n  TColor = (Red, Green);\n"),
            ("r.inc", "type TFoo = class(TObject)\nend;\n"),
            ("r.inc", "var\n  G, H: Integer;\n"),
            ("r.inc", "uses\n  SysUtils, Classes;\n"),
            ("r.inc", "unit Foo;\ninterface\nimplementation\nend.\n"),
        ],
        Language::Pascal,
    );
}

#[test]
fn keeps_an_include_with_a_php_open_tag_as_php() {
    assert_cases(
        &[
            ("page.inc", "\u{feff}  <?PHP\nfunction a() {}\n"),
            ("page.inc", "<div><?= $title ?></div>\n"),
            ("page.inc", "<p>\nprocedure Foo;\n</p>\n<?php echo 1; ?>\n"),
        ],
        Language::Php,
    );
}

#[test]
fn leaves_non_pascal_untagged_includes_on_the_php_mapping() {
    assert_cases(
        &[
            ("tbl.inc", "#define X 1\n#define Y 2\nconst int z = 3;\n"),
            ("tbl.inc", "OPCODE(ADD, 0x01)\nOPCODE(SUB, 0x02)\n"),
            ("Path.inc", "const file_t::value_type file_t::Invalid = nullptr;\n"),
            (
                "menus.inc",
                "typeset MenuHandler\n{\n\tfunction int (Menu menu, MenuAction action);\n\tfunction void (Menu menu);\n};\n",
            ),
            ("m.inc", "%define STACK 0x1000\n; comment\nfoo equ 1\nmov eax, 1\n"),
            ("s.inc", "#declare R = 1;\n#macro M(a)\n#end\n"),
            ("a.inc", "Const X = 1\nFunction Foo(a)\n  Foo = a\nEnd Function\n"),
            ("config.inc", "CC := gcc\nCFLAGS := -O2\n"),
            ("f.inc", "<script>\n  const x = 1;\n  var y = 2;\n  function go() { return x; }\n</script>\n{$title}\n"),
            ("f.inc", "<li>\n  Implementation\n</li>\n<li>\n  Begin\n</li>\n"),
        ],
        Language::Php,
    );
}
