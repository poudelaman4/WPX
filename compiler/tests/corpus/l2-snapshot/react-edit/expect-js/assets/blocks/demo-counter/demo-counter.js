import { createElement, useState } from "@wordpress/element";
import { registerBlockType } from "@wordpress/blocks";

function label_for(label) {
  let upper = label;
  let i = 0;
  while ((i < 2)) {
    upper = (upper + "!");
    i = (i + 1);
  }
  return upper;
}

function __wpx_edit_demo_counter(attributes) {
  const [count, __wpx_set_count] = useState(0);
  let shown = label_for(attributes.label);
  return createElement("div", null, createElement("span", null, count), createElement("button", { "onClick": () => __wpx_set_count((count + 1)) }, "+"), createElement("span", null, shown));
}

registerBlockType("demo/counter", {
  title: "Counter",
  edit: __wpx_edit_demo_counter,
  save: function () { return null; }
});
