unit Keep;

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
