export interface WpxError {
  code: string;
  message: string;
  data?: unknown;
}

export type WpxResult<T> = { ok: true; value: T } | { ok: false; error: WpxError };

export interface Item {
  id: number;
  name: string;
}

export interface Note {
  body: string;
}
