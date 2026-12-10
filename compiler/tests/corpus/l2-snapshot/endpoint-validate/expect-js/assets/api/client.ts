import type { Student } from "./types";

export async function postStudents(args: { name: string; email: string; code: string; bio?: string }): Promise<Student> {
  const root = (window as any).wpApiSettings?.root ?? "";
  const res = await fetch(`${root}demo/v1/students`, { method: "POST", credentials: "same-origin", headers: { "X-WP-Nonce": (window as any).wpApiSettings?.nonce ?? "" }, body: JSON.stringify(args ?? {})});
  if (!res.ok) { throw await res.json(); }
  return (await res.json()) as unknown as Student;
}

