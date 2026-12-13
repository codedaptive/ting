import { readFileSync, writeFileSync } from "fs";
import { load, parse } from "./source";
import { format } from "./json";
import { TableReport, SummaryReport } from "./report";
import type { Row } from "./csv";

function read(path: string): string {
  return readFileSync(path, "utf8");
}

function lowStock(rows: Row[], threshold: number): Row[] {
  return rows.filter((row) => row.quantity < threshold);
}

function printReports(rows: Row[]): void {
  const table = new TableReport(rows);
  console.log(table.render());
  console.log(new SummaryReport(rows).render());
  writeFileSync("inventory.csv", table.export());
}

function alerts(rows: Row[]): string {
  function format(row: Row): string {
    return `LOW ${row.sku} (${row.quantity} left)`;
  }
  return lowStock(rows, 5).map(format).join("\n");
}

export function main(args: string[]): void {
  const rows = args[0] === "-" ? parse(read("/dev/stdin")) : load(args[0], read);
  printReports(rows);
  console.log(alerts(rows));
  if (args[1] === "--json") {
    console.log(format(lowStock(rows, 5)));
  }
}

main(process.argv.slice(2));
