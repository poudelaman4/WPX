import type { Student } from "./types";

export async function getStudents(args: { page?: number; per_page?: number }): Promise<{ items: Student[]; page: number; per_page: number; total: number }> {
  const root = (window as any).wpApiSettings?.root ?? "";
  const qs = args ? "?" + Object.entries(args).filter(function (kv) { return kv[1] !== undefined && kv[1] !== null; }).map(function (kv) { return kv[0] + "=" + encodeURIComponent(String(kv[1])); }).join("&") : "";
  const res = await fetch((`${root}demo/v1/students` + qs), { method: "GET", credentials: "same-origin", headers: { "X-WP-Nonce": (window as any).wpApiSettings?.nonce ?? "" }});
  if (!res.ok) { throw await res.json(); }
  return (await res.json()) as unknown as { items: Student[]; page: number; per_page: number; total: number };
}

