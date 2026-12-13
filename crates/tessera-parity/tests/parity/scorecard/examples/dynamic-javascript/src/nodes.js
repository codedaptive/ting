import { escapeHtml } from "./escape.js";

export class Block {
  constructor(children = []) {
    this.children = children;
  }

  render() {
    return this.open() + this.body() + this.close();
  }

  open() {
    return "";
  }

  body() {
    return this.children.map((child) => child.render()).join("");
  }

  close() {
    return "";
  }

  toText() {
    return this.children.map((child) => child.toText()).join("\n");
  }
}

export class Text extends Block {
  constructor(value) {
    super();
    this.value = value;
  }

  render() {
    return escapeHtml(this.value);
  }

  toText() {
    return this.value;
  }
}

export class Heading extends Block {
  constructor(level, children) {
    super(children);
    this.level = level;
  }

  open() {
    return `<h${this.level}>`;
  }

  close() {
    return `</h${this.level}>\n`;
  }
}

export class Paragraph extends Block {
  open() {
    return "<p>";
  }

  close() {
    return "</p>\n";
  }
}

export class List extends Block {
  open() {
    return "<ul>\n";
  }

  body() {
    return this.children.map((child) => `  <li>${child.render()}</li>\n`).join("");
  }

  close() {
    return "</ul>\n";
  }

  toText() {
    return this.children.map((child) => `- ${child.toText()}`).join("\n");
  }
}
