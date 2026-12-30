import { readFile } from "node:fs/promises";
import { Block } from "./nodes.js";
import { buildNode } from "./handlers.js";
import { mapLines } from "./transforms.js";

export function parseDocument(source) {
  return new Block(mapLines(source, buildNode));
}

export function output(doc, format) {
  const write = format === "text" ? doc.toText : doc.render;
  return write.call(doc);
}

async function run(args) {
  const [path, format = "html"] = args;
  const source = await readFile(path, "utf8");
  process.stdout.write(output(parseDocument(source), format) + "\n");
}

run(process.argv.slice(2)).catch((error) => {
  console.error(error.message);
  process.exitCode = 1;
});
