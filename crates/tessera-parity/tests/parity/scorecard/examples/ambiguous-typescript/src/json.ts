import type { Row } from "./csv";

interface Inventory {
  items: Row[];
}

export function parse(text: string): Row[] {
  const data: Inventory = JSON.parse(text);
  return data.items.map(normalize);
}

function normalize(row: Row): Row {
  return { ...row, quantity: Math.max(0, Math.floor(row.quantity)) };
}

export function format(rows: Row[]): string {
  return JSON.stringify({ items: rows }, null, 2);
}

export function load(path: string, read: (path: string) => string): Row[] {
  return parse(read(path));
}
