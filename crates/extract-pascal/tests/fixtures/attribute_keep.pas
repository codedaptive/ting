unit Keep;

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
