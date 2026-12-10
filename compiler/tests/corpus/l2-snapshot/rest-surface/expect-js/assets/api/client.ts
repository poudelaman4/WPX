export async function putItemsById(id: string, args: { qty?: number; note?: string | null; at?: string | null }): Promise<{ id: number; qty: number; note: string | null; at: string | null }> {
  const root = (window as any).wpApiSettings?.root ?? "";
  const res = await fetch(`${root}demo/v1/items/${encodeURIComponent(id)}`, { method: "PUT", credentials: "same-origin", headers: { "X-WP-Nonce": (window as any).wpApiSettings?.nonce ?? "" }, body: JSON.stringify(args ?? {})});
  if (!res.ok) { throw await res.json(); }
  return (await res.json()) as unknown as { id: number; qty: number; note: string | null; at: string | null };
}

export async function patchItemsById(id: string, args: { qty?: number | null }): Promise<{ qty: number | null }> {
  const root = (window as any).wpApiSettings?.root ?? "";
  const res = await fetch(`${root}demo/v1/items/${encodeURIComponent(id)}`, { method: "PATCH", credentials: "same-origin", headers: { "X-WP-Nonce": (window as any).wpApiSettings?.nonce ?? "" }, body: JSON.stringify(args ?? {})});
  if (!res.ok) { throw await res.json(); }
  return (await res.json()) as unknown as { qty: number | null };
}

export async function deleteItemsById(id: string): Promise<{ deleted: string }> {
  const root = (window as any).wpApiSettings?.root ?? "";
  const res = await fetch(`${root}demo/v1/items/${encodeURIComponent(id)}`, { method: "DELETE", credentials: "same-origin", headers: { "X-WP-Nonce": (window as any).wpApiSettings?.nonce ?? "" }});
  if (!res.ok) { throw await res.json(); }
  return (await res.json()) as unknown as { deleted: string };
}

export async function postItems(args: { qty?: number }): Promise<{ qty: number }> {
  const root = (window as any).wpApiSettings?.root ?? "";
  const res = await fetch(`${root}demo/v1/items`, { method: "POST", credentials: "same-origin", headers: { "X-WP-Nonce": (window as any).wpApiSettings?.nonce ?? "" }, body: JSON.stringify(args ?? {})});
  if (!res.ok) { throw await res.json(); }
  return (await res.json()) as unknown as { qty: number };
}

