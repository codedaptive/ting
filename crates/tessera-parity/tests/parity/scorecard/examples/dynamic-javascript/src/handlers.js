import { Heading, List, Paragraph, Text } from "./nodes.js";
import { inline } from "./transforms.js";

function words(rest) {
  return [new Text(inline(rest))];
}

export const handlers = {
  h1: (rest) => new Heading(1, words(rest)),
  h2: (rest) => new Heading(2, words(rest)),
  p: (rest) => new Paragraph(words(rest)),
  ul: (rest) => new List(rest.split(";").map((item) => new Text(inline(item)))),
};

export function buildNode(line) {
  const match = /^\.(\w+)\s+(.*)$/.exec(line);
  if (!match) {
    return handlers.p(line);
  }
  const [, name, rest] = match;
  return name in handlers ? handlers[name](rest) : handlers.p(line);
}
