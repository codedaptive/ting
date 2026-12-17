// codechi:test zut
use super::looks_like_pascal_include::looks_like_pascal_include;

const DIRECTIVES: &str = "{ Compiler version switches }\n{$IFDEF VER150}\n  {$DEFINE DELPHI7}\n{$ENDIF}\n{$IFNDEF FPC}\n  {$WARN SYMBOL_PLATFORM OFF}\n{$ELSE}\n  {$MODE DELPHI}{$H+}\n{$ENDIF}\n";
const ROUTINES: &str = "procedure Foo;\nbegin\n  WriteLn('foo');\nend;\n\nfunction Bar(A: Integer): Integer;\nbegin\n  Result := A + 1;\nend;\n";

#[test]
fn reads_directive_only_includes_as_pascal() {
    for source in [DIRECTIVES, "{$I other.inc}\n", "{$R-}\n{$Q-}\n", "{$define FOO}\n", "{%MainUnit ../controls.pp}\n{ comment }\n"] {
        assert!(looks_like_pascal_include(source), "{source}");
    }
}

#[test]
fn skips_a_leading_bom_and_crlf() {
    assert!(looks_like_pascal_include("\u{feff}{$IFDEF WIN32}\r\n{$DEFINE X}\r\n{$ENDIF}\r\n"));
    assert!(looks_like_pascal_include("\u{feff}procedure Foo;\r\n"));
}

#[test]
fn reads_declaration_fragments_as_pascal() {
    for source in [
        ROUTINES,
        "procedure Foo;\nfunction Bar(A: Integer): Integer;\n",
        "procedure TForm1.Button1Click(Sender: TObject);\n",
        "const\n  X = 1;\n",
        "const // ids\n{ Internal functions }\n   fpc_in_lo = 1;\n",
        "const Max: Integer = 10;\n",
        "type\n  TColor = (Red, Green);\n",
        "type TFoo = class(TObject)\nend;\n",
        "var\n  G, H: Integer;\n",
        "uses\n  SysUtils, Classes;\n",
        "unit Foo;\ninterface\nimplementation\nend.\n",
    ] {
        assert!(looks_like_pascal_include(source), "{source}");
    }
}

#[test]
fn keeps_a_php_tag_and_untagged_non_pascal_out() {
    for source in [
        "<?php\nfunction mymodule_help() {}\n",
        "\u{feff}  <?PHP\nfunction a() {}\n",
        "<div><?= $title ?></div>\n",
        "<p>\nprocedure Foo;\n</p>\n<?php echo 1; ?>\n",
        "#define X 1\n#define Y 2\nconst int z = 3;\n",
        "OPCODE(ADD, 0x01)\nOPCODE(SUB, 0x02)\n",
        "const file_t::value_type file_t::Invalid = nullptr;\n",
        "typeset MenuHandler\n{\n\tfunction int (Menu menu, MenuAction action);\n\tfunction void (Menu menu);\n};\n",
        "%define STACK 0x1000\n; comment\nfoo equ 1\nmov eax, 1\n",
        "#declare R = 1;\n#macro M(a)\n#end\n",
        "Const X = 1\nFunction Foo(a)\n  Foo = a\nEnd Function\n",
        "CC := gcc\nCFLAGS := -O2\n",
        "<script>\n  const x = 1;\n  var y = 2;\n  function go() { return x; }\n</script>\n{$title}\n",
        "<li>\n  Implementation\n</li>\n<li>\n  Begin\n</li>\n",
        "var\n  X:: Integer;\n",
    ] {
        assert!(!looks_like_pascal_include(source), "{source}");
    }
}
