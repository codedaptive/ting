unit Keep;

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
