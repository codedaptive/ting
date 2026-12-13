import { Row, format as toCsv } from "./csv";

export class TableReport {
  constructor(private readonly rows: Row[]) {}

  render(): string {
    return this.rows.map((row) => this.format(row)).join("\n");
  }

  format(row: Row): string {
    return `${row.sku.padEnd(10)} ${row.name.padEnd(24)} ${String(row.quantity).padStart(6)}`;
  }

  export(): string {
    return toCsv(this.rows);
  }
}

export class SummaryReport {
  constructor(private readonly rows: Row[]) {}

  render(): string {
    return this.format(this.total());
  }

  format(value: number): string {
    return `Total stock value: ${value.toFixed(2)}`;
  }

  private total(): number {
    return this.rows.reduce((sum, row) => sum + row.quantity * row.price, 0);
  }
}
