export class Mailer {
  send(): void {}
}

export class Shipper {
  ship(): void {}
}

class Holder {
  private mailer: Mailer;
  constructor(private shipper: Shipper) {
    this.mailer = new Mailer();
  }
}

export class Child extends Holder {
  notify(): void {
    this.mailer.send();
  }
  deliver(): void {
    this.shipper.ship();
  }
}

export class EngineBase {
  start(): void {}
}

export interface Stoppable {
  halt(): void;
}

export class Engine extends EngineBase implements Stoppable {
  halt(): void {}
}

class Garage {
  private engine: Engine;
}

export class Mechanic extends Garage {
  fix(): void {
    this.engine.start();
  }
}
