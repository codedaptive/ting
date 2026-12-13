const HTML = { "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" };

export function Escaper(table) {
  this.table = table;
  this.pattern = new RegExp(`[${Object.keys(table).join("")}]`, "g");
}

Escaper.prototype.escape = function (text) {
  return text.replace(this.pattern, (ch) => this.table[ch]);
};

const html = new Escaper(HTML);

export function escapeHtml(text) {
  return html.escape(String(text));
}
