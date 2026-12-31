import loadCsv, { parse as parseCsv } from "./csv";
import * as json from "./json";
import type { Row } from "./csv";

export type Reader = (path: string) => string;

export function load(path: string, read: Reader): Row[] {
  if (path.endsWith(".json")) {
    return json.load(path, read);
  }
  return loadCsv(path, read);
}

export function parse(text: string): Row[] {
  return text.trimStart().startsWith("{") ? json.parse(text) : parseCsv(text);
}
