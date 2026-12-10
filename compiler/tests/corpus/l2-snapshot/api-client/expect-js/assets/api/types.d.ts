export interface WpxError {
  code: string;
  message: string;
  data?: unknown;
}

export type WpxResult<T> = { ok: true; value: T } | { ok: false; error: WpxError };

export interface Student {
  id: number;
  name: string;
  email: string;
  balance: string;
  nickname: string | null;
  created_at: string;
}
