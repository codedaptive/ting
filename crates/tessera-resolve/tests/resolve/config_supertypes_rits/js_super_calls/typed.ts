class Base {
  save(): void {}
}

class Peer {
  save(): void {}
  extra(): void {}
}

class Child extends Base implements Peer {
  save(): void { super.save(); }
  extra(): void { super.extra(); }
}
