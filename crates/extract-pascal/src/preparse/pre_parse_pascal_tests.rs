// codechi:test zit
use super::pre_parse_pascal;

const OVERRIDES: &str = r###"unit Marks;

interface

type
  TMarkList = class(TObjectList)
  protected
    function GetItem(Index: Integer): TObject;
    property OwnsObjects;
  public
    constructor Create;
    property Items[Index: Integer]: TObject read GetItem; default;
  end;

  TEditor = class(TCustomControl)
  published
    property Align;
    property Cursor default crIBeam;
    class property Tag;
    property Lines: TStrings read FLines;
    procedure Paint;
  end;

implementation

procedure TEditor.Paint;
begin
  Refresh(1);
end;

end.
"###;

const HEADERS: &str = r###"unit Headers;

interface

procedure KeyUp;
function Size: Integer;
procedure Generate;

implementation

procedure KeyUp;
{$IFDEF LINUX}
var
  Code: Byte;
{$ENDIF}
begin
  Translate(1);
end;

function Size: Integer; {$IFDEF HASINLINE}inline;{$ENDIF}
begin
  Result := Measure(1);
end;

procedure Generate;
{$IFDEF LLVM}
{$IFDEF LLVM_EXECUTE}
var
  Engine: Pointer;
{$ENDIF}
{$ENDIF}
begin
  Emit(1);
end;

end.
"###;

const BEGINS: &str = r###"unit Begins;

interface

procedure Click;
procedure After;

implementation

procedure Click;
var
  I: Integer;
{$IFDEF FOLDING}
  Index: Integer;
begin
  Fold(1);
  if I > 0 then
  begin
    Exit;
  end;
{$ELSE}
begin
{$ENDIF}
  Paint(1);
end;

procedure After;
begin
  Finish(1);
end;

end.
"###;

const ASSEMBLER: &str = r###"unit Assembler;

interface

function Log2Of(const V: Double): Double;
function DivMod10(var Dividend: Cardinal): Cardinal;
procedure Fill(P: Pointer);
procedure After;

implementation

procedure Fill(P: Pointer);
{$IFDEF FPC}nostackframe; assembler; asm {$ELSE} asm .noframe {$ENDIF}
  mov eax, 1
end;

function Log2Of(const V: Double): Double;
{$IFDEF WIN32_ASM}
asm
  fld1
  fld V
  fyl2x
{$ELSE}
begin
  Result := Log2(V);
{$ENDIF}
end;

function DivMod10(var Dividend: Cardinal): Cardinal;
{$IFNDEF WIN32_ASM}
var
  Divided: Cardinal;
begin
  Divided := Dividend div 10;
  Result := Remainder(Dividend, Divided);
{$ELSE}
const
  C10: Cardinal = 10;
asm
  mov ecx, eax
  div C10
{$ENDIF}
end;

procedure After;
begin
  Finish(1);
end;

end.
"###;

const RERAISES: &str = r###"unit Reraises;

interface

procedure Load;
procedure Parse;

implementation

procedure Load;
begin
  try
    Read(1);
  except
    Log(1);
    raise;
  end
end;

procedure Parse;
begin
  try
    Scan(1);
  except
    on E: EConvertError do
      Recover(1);
    else raise
  end;
end;

end.
"###;

const RECORDS: &str = r###"unit Records;

interface

type
  TClient = class
  private
    fIn: record
      Headers: Pointer;
      URL, Method: string;
    end;
    fRows: array of packed record
      Id: Integer;
    end;
    fCount: Integer;
  public
    procedure Send;
  end;

  TCaches = array[1..4] of record
    Size: Integer;
  end;

  TState = record
    Seed: Integer;
    Data: record
      case Integer of
        0: (Lc: Pointer)
    end
  end;

var
  PosixInject: record
    GetSmbios: function(Index: Integer): string;
    OnIdle: procedure of object;
  end;
  Ready: Boolean;

const
  Origin: record X, Y: Integer; end = (X: 0; Y: 0);

implementation

procedure TClient.Send;
begin
  Post(fIn.URL);
end;

end.
"###;

const LABELS: &str = r###"unit Labels;

interface

function Find(P: PChar): Integer;
procedure After;

implementation

function Find(P: PChar): Integer;
label
  fnd, quit;
begin
  Result := 0;
  if P = nil then
    goto quit;
  if Match(P) then
    goto fnd;
  goto quit;
fnd:
  Result := 1;
quit:
end;

procedure After;
begin
  Finish(1);
end;

end.
"###;

const ALTERNATIVES: &str = r###"unit Alternatives;

interface

function Repeated(Op: Integer): Integer;
function Pick(Lookup: Pointer): Integer;

implementation

function Repeated(Op: Integer): Integer;
begin
  Result := 0;
  case Op of
    1:
      {$IFDEF UNICODE}
      begin
        CountWide(Result);
      end;
      {$ELSE}
      while Result < 10 do
        CountAnsi(Result);
      {$ENDIF}
    2:
      Result := 2;
  end;
end;

function Pick(Lookup: Pointer): Integer;
begin
  if Lookup = nil then
    {$IFDEF ASMX86}
    Result := PosAsm(0)
    {$ELSE}
    Result := PosPas(0)
    {$ENDIF}
  else
    Result := PosLookup(Lookup);
end;

end.
"###;

const DELPHI_KEEP: &str = r###"unit Keep;

interface

type
  TList<T: record> = class
    property Items[Index: Integer]: T read GetItem; default;
    property Count: Integer read FCount;
    Value: {$IFDEF CPU64} Int64 {$ELSE} Integer {$ENDIF};
  end;
  TRec = record
    X: Integer;
  end;

function Load: Integer;

implementation

function Load: Integer;
{$IFDEF PUREPASCAL}
var
  I: Integer;
begin
  Result := Read(I);
end;
{$ELSE}
asm
  mov eax, 1
end;
{$ENDIF}

procedure Run;
begin
  with List do
    {$IFDEF CPU64}
    if A = B then
    {$ELSE}
    if C = D then
    {$ENDIF}
      Exit;
  if Ready then {$IFDEF X} Go(1); {$ELSE} Stay(1); {$ENDIF}
  raise EAbort.Create('stop');
  WriteLn('raise; property X; quit:');
end;

end.
"###;

const FORMS: &str = r###"unit Forms;

interface

implementation

procedure Run(const D: TDictionary<string, TList<Integer>>; const L: TArray<TItem>);
begin
  for var P: TPair<string, TList<Integer>> in D do
    P.Value.Clear;
  for var Q: System.Generics.Collections.TPair<string, Integer> in Pairs do Q.Free;
  TParallel.For(0, 9, procedure(I: Integer)
    begin
      for var X in L do X.Reset;
    end);
  if Assigned(L) then for var Y in L do Y.Done;
end;

end.
"###;

const FOR_KEEP: &str = r###"unit Keep;

interface

type
  TStringHelper = record helper for string
    function Upper: string;
  end;

implementation

procedure Run(const L: TArray<Integer>);
var
  N: Integer;
begin
  for var I := 0 to 9 do Use(I);
  for var J: Integer := 0 to 9 do Use(J);
  for N in L do Use(N);
  for N := High(L) downto 0 do Use(N);
  // for var Old in L do Use(Old);
  { for var Older in L do }
  WriteLn('for var Text in L do');
end;

end.
"###;

const ATTRIBUTE_KEEP: &str = r###"unit Keep;

interface

type
  TOwner = class
  private
    [Weak] FOwner: TObject;
    FItems: array[0..1] of Integer;
  public
    [MVCPath('/x')]
    procedure Get(const Options: TOptions = [ooA, ooB]; Count: Integer = 1);
    property Items[Index: Integer]: Integer read GetItem;
  end;

implementation

{ procedure Old(const [ref] A: Integer); }
// function Older([ref] const A: Integer): Integer;

procedure TOwner.Get(const Options: TOptions = [ooA, ooB]; Count: Integer = 1);
begin
  Foo([1, 2]);
  Bar(Format('%d', [Count]), [ooA]);
  WriteLn('procedure Fake(const [ref] A: Integer)');
  FItems[0] := Ord(ooA in [ooA]);
  Count := Operator([1, 2]); // Delphi doesn't reserve `operator`
end;

end.
"###;


fn parse_whole(code: &str) {
    let mut parser = ::tree_sitter::Parser::new();
    parser.set_language(&crate::pascal::pascal_grammar()).unwrap();
    let tree = parser.parse(pre_parse_pascal(code), None).unwrap();
    let root = tree.root_node();
    assert!(!root.has_error(), "{}", root.to_sexp());
    assert!((0..root.named_child_count()).any(|i| root.named_child(i).unwrap().kind() == "unit"));
}

macro_rules! whole_test {
    ($name:ident, $fixture:ident) => {
        // pascal-delphi-syntax.test.ts:364-375 and :27-32
        #[test]
        fn $name() { parse_whole($fixture); }
    };
}
whole_test!(preparse_republished_properties_parse, OVERRIDES);
whole_test!(preparse_conditional_headers_parse, HEADERS);
whole_test!(preparse_duplicate_begins_parse, BEGINS);
whole_test!(preparse_assembler_branches_parse, ASSEMBLER);
whole_test!(preparse_reraises_parse, RERAISES);
whole_test!(preparse_anonymous_records_parse, RECORDS);
whole_test!(preparse_trailing_labels_parse, LABELS);
whole_test!(preparse_alternative_statements_parse, ALTERNATIVES);

// pascal-for-in-var.test.ts:151-176
#[test]
fn preparse_generic_dotted_and_nested_loops_parse_without_error() {
    let mut parser = ::tree_sitter::Parser::new();
    parser.set_language(&crate::pascal::pascal_grammar()).unwrap();
    let tree = parser.parse(pre_parse_pascal(FORMS), None).unwrap();
    assert!(!tree.root_node().has_error(), "{}", tree.root_node().to_sexp());
}

// pascal-delphi-syntax.test.ts:428-431
#[test]
fn preparse_wraps_case_alternatives() {
    assert_eq!(pre_parse_pascal("  1: {$IFDEF U} A(1); {$ELSE} B(2); {$ENDIF}\n"),
        "  1: begin      A(1); ;       B(2); end;    \n");
}

// pascal-delphi-syntax.test.ts:428-432
#[test]
fn preparse_rewrites_anonymous_record() {
    assert_eq!(pre_parse_pascal("  Data: record X: Integer; end;\n"),
        format!("  Data: string{};\n", " ".repeat(" X: Integer; end".len())));
}

// pascal-delphi-syntax.test.ts:428-433
#[test]
fn preparse_rewrites_packed_record_before_end() {
    assert_eq!(pre_parse_pascal("  Data: packed record X: Integer; end end;\n"),
        format!("  Data: string{};   end;\n", " ".repeat(" record X: Integer; ".len())));
}

// pascal-delphi-syntax.test.ts:428-434
#[test]
fn preparse_replaces_reraise_before_end_with_statement() {
    assert_eq!(pre_parse_pascal("  else raise\n  end;\n"), "  else ;    \n  end;\n");
}

// pascal-delphi-syntax.test.ts:437-485
#[test]
fn preparse_leaves_supported_delphi_syntax() {
    assert_eq!(pre_parse_pascal(DELPHI_KEEP), DELPHI_KEEP);
}

// pascal-for-in-var.test.ts:190-205
#[test]
fn preparse_blanks_loop_var_and_generic_type_across_crlf() {
    let input = "for var lItem in AList do\r\nfor var lHandle: THandle in lHandles do\r\nfor var P: TPair<string, TList<Integer>>\r\n  in D do";
    let expected = format!("for     lItem in AList do\r\nfor     lHandle{}in lHandles do\r\nfor     P{}\r\n  in D do", " ".repeat(10), " ".repeat(31));
    assert_eq!(pre_parse_pascal(input), expected);
}

// pascal-for-in-var.test.ts:208-235
#[test]
fn preparse_leaves_other_for_forms() {
    assert_eq!(pre_parse_pascal(FOR_KEEP), FOR_KEEP);
}

// pascal-param-attributes.test.ts:161-171
#[test]
fn preparse_blanks_only_parameter_attributes_across_crlf() {
    let query = "[MVCFromQueryString('q', '')]";
    let page = "[MVCFromHeader('X-Page')]";
    let input = format!("procedure Search(const {query} Query: string;\r\n  {page}\r\n  Page: Integer);");
    let expected = format!("procedure Search(const {} Query: string;\r\n  {}\r\n  Page: Integer);", " ".repeat(query.len()), " ".repeat(page.len()));
    let output = pre_parse_pascal(&input);
    assert_eq!(output.encode_utf16().count(), input.encode_utf16().count());
    assert_eq!(output, expected);
}

// pascal-param-attributes.test.ts:174-206
#[test]
fn preparse_leaves_brackets_outside_parameters() {
    assert_eq!(pre_parse_pascal(ATTRIBUTE_KEEP), ATTRIBUTE_KEEP);
}

// pascal-delphi-syntax.test.ts:418-425; also the other ported fork inputs.
#[test]
fn preparse_preserves_utf16_length_and_line_break_positions() {
    let cases = [OVERRIDES, HEADERS, BEGINS, ASSEMBLER, RERAISES, RECORDS, LABELS, ALTERNATIVES,
        DELPHI_KEEP, FORMS, FOR_KEEP, ATTRIBUTE_KEEP,
        "  1: {$IFDEF U} A(1); {$ELSE} B(2); {$ENDIF}\n", "  Data: record X: Integer; end;\n",
        "  Data: packed record X: Integer; end end;\n", "  else raise\n  end;\n",
        "for var lItem in AList do\r\nfor var lHandle: THandle in lHandles do\r\nfor var P: TPair<string, TList<Integer>>\r\n  in D do",
        "procedure Search(const [MVCFromQueryString('q', '')] Query: string;\r\n  [MVCFromHeader('X-Page')]\r\n  Page: Integer);"];
    for code in cases {
        for input in [code.to_owned(), code.replace('\n', "\r\n")] {
            let original: Vec<u16> = input.encode_utf16().collect();
            let output: Vec<u16> = pre_parse_pascal(&input).encode_utf16().collect();
            assert_eq!(output.len(), original.len());
            let breaks = |s: &[u16]| s.iter().enumerate().filter(|(_, c)| **c == 10 || **c == 13).map(|(i, c)| (i, *c)).collect::<Vec<_>>();
            assert_eq!(breaks(&output), breaks(&original));
        }
    }
}

