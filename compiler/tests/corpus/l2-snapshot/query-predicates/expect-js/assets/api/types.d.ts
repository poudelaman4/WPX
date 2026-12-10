export interface WpxError {
  code: string;
  message: string;
  data?: unknown;
}

export type WpxResult<T> = { ok: true; value: T } | { ok: false; error: WpxError };

export interface Item {
  id: number;
  name: string;
  qty: number;
  active: boolean;
  note: string | null;
  seen_at: string | null;
}
