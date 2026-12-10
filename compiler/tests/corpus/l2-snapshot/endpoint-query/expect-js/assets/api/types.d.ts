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
  status: string;
  balance: string;
  bio_html: string;
  created_at: string;
}
