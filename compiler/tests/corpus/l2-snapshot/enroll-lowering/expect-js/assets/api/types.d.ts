export interface WpxError {
  code: string;
  message: string;
  data?: unknown;
}

export type WpxResult<T> = { ok: true; value: T } | { ok: false; error: WpxError };

export interface Student {
  id: number;
  balance: string;
}

export interface Course {
  id: number;
  fee: string;
}

export interface Enrollment {
  id: number;
  student: number;
  course: number;
}
