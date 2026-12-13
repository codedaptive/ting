export function pipeline(...steps) {
  return (text) => steps.reduce((value, step) => step(value), text);
}

export function collapseSpaces(text) {
  return text.replace(/\s+/g, " ");
}

export function smartQuotes(text) {
  return text.replace(/"([^"]*)"/g, "“$1”");
}

export const inline = pipeline((text) => text.trim(), collapseSpaces, smartQuotes);

export function mapLines(text, fn) {
  return text
    .split("\n")
    .filter((line) => line.trim() !== "")
    .map(fn);
}
