import Data, { Store2 as S, Peer2 as P, Base2 } from './parents';

class Cached2 extends S {
  save(): void { super.save(); }
}

class Users extends Data {
  load(): void { super.load(); }
}

class Kid extends Base2 implements P {
  extra(): void { super.extra(); }
}
