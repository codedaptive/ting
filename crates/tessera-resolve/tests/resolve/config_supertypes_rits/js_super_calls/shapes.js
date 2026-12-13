class A {
  copy(x) { return x; }
  static make() { return new A(); }
}

class B extends A {
  m(x) { super.copy(x); }
  n() { super.missing(); }
  copy(x) { return super.copy(x); }
  static make() { return super.make(); }
  later() { const go = () => super.copy(1); return go(); }
}

class C extends B {
  deep(x) { super.copy(x); }
  plain(x) { this.copy(x); }
}

class Root {
  start() { return 1; }
}

class Leaf extends Root {
  run() { super.start(); }
  log() { console.log(1); JSON.stringify({}); }
}
