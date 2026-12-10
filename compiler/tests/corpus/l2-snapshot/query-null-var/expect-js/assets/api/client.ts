import type { Item } from "./types";

export async function getItems(args: { note?: string | null; min_qty?: number }): Promise<Item[]> {
  const root = (window as any).wpApiSettings?.root ?? "";
  const qs = args ? "?" + Object.entries(args).filter(function (kv) { return kv[1] !== undefined && kv[1] !== null; }).map(function (kv) { return kv[0] + "=" + encodeURIComponent(String(kv[1])); }).join("&") : "";
  const res = await fetch((`${root}demo/v1/items` + qs), { method: "GET", credentials: "same-origin", headers: { "X-WP-Nonce": (window as any).wpApiSettings?.nonce ?? "" }});
  if (!res.ok) { throw await res.json(); }
  return (await res.json()) as unknown as Item[];
}

