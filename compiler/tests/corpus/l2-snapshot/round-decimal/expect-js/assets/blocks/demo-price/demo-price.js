import { createElement } from "@wordpress/element";
import { registerBlockType } from "@wordpress/blocks";

function __wpx_roundDecimal(s, scale) {
  let str = String(s ?? "0");
  let neg = false;
  if (str.startsWith("-")) { neg = true; str = str.slice(1); }
  const dot = str.indexOf(".");
  const intPart = dot < 0 ? str : str.slice(0, dot);
  const frac = dot < 0 ? "" : str.slice(dot + 1);
  let digits = (intPart + frac).replace(/^0+(?=\d)/, "");
  if (digits === "") digits = "0";
  const cur = frac.length;
  if (scale >= cur) {
    const f = frac.padEnd(scale, "0");
    const res = scale === 0 ? intPart : intPart + "." + f;
    return (neg && !/^0*$/.test(intPart + f) ? "-" : "") + res;
  }
  const drop = cur - scale;
  let keep = digits.slice(0, Math.max(0, digits.length - drop));
  const firstDropped = drop > 0 && digits.length > keep.length ? Number(digits[keep.length]) : 0;
  if (firstDropped >= 5) {
    const arr = keep.split("");
    let i = arr.length - 1;
    let carry = 1;
    while (i >= 0 && carry) { const d = Number(arr[i]) + carry; arr[i] = String(d % 10); carry = d >= 10 ? 1 : 0; i--; }
    if (carry) arr.unshift("1");
    keep = arr.join("");
  }
  if (/^0*$/.test(keep)) neg = false;
  if (scale === 0) return (neg ? "-" : "") + (keep === "" ? "0" : keep);
  const padded = keep.padStart(scale + 1, "0");
  return (neg ? "-" : "") + padded.slice(0, padded.length - scale) + "." + padded.slice(padded.length - scale);
}

function quantize(x) {
  return __wpx_roundDecimal(x, 2);
}

function __wpx_edit_demo_price(attributes) {
  let shown = quantize(attributes.amount);
  return createElement("span", null, shown);
}

registerBlockType("demo/price", {
  title: "Price",
  edit: __wpx_edit_demo_price,
  save: function () { return null; }
});
