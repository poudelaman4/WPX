import { createElement } from "@wordpress/element";
import { registerBlockType } from "@wordpress/blocks";
import { InspectorControls } from "@wordpress/block-editor";
import { TextControl, ToggleControl } from "@wordpress/components";

function __wpx_edit_demo_profile(attributes, set_attributes) {
  return createElement("div", null, createElement("h2", null, attributes.heading), createElement(InspectorControls, null, createElement(TextControl, { "label": "Heading", "value": attributes.heading, "onChange": () => setAttributes({ "heading": attributes.heading }) }), createElement(ToggleControl, { "label": "Active", "checked": attributes.active, "onChange": () => setAttributes({ "active": !(attributes.active) }) })));
}

registerBlockType("demo/profile", {
  title: "Profile",
  edit: __wpx_edit_demo_profile,
  save: function () { return null; }
});
