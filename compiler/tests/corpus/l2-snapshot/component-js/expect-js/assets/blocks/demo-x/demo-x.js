import { createElement } from "@wordpress/element";
import { registerBlockType } from "@wordpress/blocks";

function __wpx_component_labeled_span(text) {
  return createElement("span", { "className": "lbl" }, text);
}

function __wpx_edit_demo_x(attributes) {
  return createElement("div", null, __wpx_component_labeled_span(attributes.heading));
}

registerBlockType("demo/x", {
  title: "X",
  edit: __wpx_edit_demo_x,
  save: function () { return null; }
});
