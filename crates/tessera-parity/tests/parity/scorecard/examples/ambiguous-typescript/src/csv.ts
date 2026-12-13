export interface Row {
  sku: string;
  name: string;
  quantity: number;
  price: number;
}

export function parse(text: string): Row[] {
  return text
    .split("\n")
    .filter((line) => line.trim().length > 0)
    .slice(1)
    .map(parseLine);
}

function parseLine(line: string): Row {
  const [sku, name, quantity, price] = line.split(",").map((cell) => cell.trim());
  return { sku, name, quantity: Number(quantity), price: Number(price) };
}

export function format(rows: Row[]): string {
  const body = rows.map((row) => [row.sku, row.name, row.quantity, row.price].join(","));
  return ["sku,name,quantity,price", ...body].join("\n");
}

export default function load(path: string, read: (path: string) => string): Row[] {
  return parse(read(path));
}
