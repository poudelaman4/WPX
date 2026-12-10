import type { Student } from "./types";

export async function getStudentsById(id: string): Promise<Student | null> {
  const root = (window as any).wpApiSettings?.root ?? "";
  const res = await fetch(`${root}demo/v1/students/${encodeURIComponent(id)}`, { method: "GET", credentials: "same-origin", headers: { "X-WP-Nonce": (window as any).wpApiSettings?.nonce ?? "" }});
  if (!res.ok) { throw await res.json(); }
  return (await res.json()) as unknown as Student | null;
}

export async function postStudents(args: { source?: string; name: string; email: string }): Promise<Student> {
  const root = (window as any).wpApiSettings?.root ?? "";
  const res = await fetch(`${root}demo/v1/students`, { method: "POST", credentials: "same-origin", headers: { "X-WP-Nonce": (window as any).wpApiSettings?.nonce ?? "" }, body: JSON.stringify(args ?? {})});
  if (!res.ok) { throw await res.json(); }
  return (await res.json()) as unknown as Student;
}

export async function deleteStudentsById(id: string): Promise<{ deleted: string }> {
  const root = (window as any).wpApiSettings?.root ?? "";
  const res = await fetch(`${root}demo/v1/students/${encodeURIComponent(id)}`, { method: "DELETE", credentials: "same-origin", headers: { "X-WP-Nonce": (window as any).wpApiSettings?.nonce ?? "" }});
  if (!res.ok) { throw await res.json(); }
  return (await res.json()) as unknown as { deleted: string };
}

