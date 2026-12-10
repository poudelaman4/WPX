import { createElement } from "@wordpress/element";
import { registerBlockType } from "@wordpress/blocks";

function __wpx_escUrl(value) {
  const s = String(value ?? "").trim();
  if (/^(https?:|mailto:|tel:)/i.test(s)) return s;
  if (/^[a-z][a-z0-9+.-]*:/i.test(s)) return "";
  return s;
}

function __wpx_edit_demo_card(attributes) {
  let rows = ["one", "two"];
  return createElement("div", { "className": "card", "title": attributes.heading }, createElement("h2", null, attributes.heading), createElement("a", { "href": __wpx_escUrl(attributes.url) }, "Open"), createElement("ul", null, createElement("table", null, createElement("tbody", null, rows.map(function (item) { return createElement("tr", null, createElement("li", null, item)); })))));
}

registerBlockType("demo/card", {
  title: "Card",
  category: "widgets",
  edit: __wpx_edit_demo_card,
  save: function () { return null; }
});
