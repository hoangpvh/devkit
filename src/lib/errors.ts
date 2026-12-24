import type { MessageKey, Translator } from "../i18n/messages";
import { en } from "../i18n/en";

type ErrorKey = Extract<MessageKey, `error.${string}`>;
export type ErrorCode = ErrorKey extends `error.${infer Code}` ? Code : never;

export interface AppError {
  code: ErrorCode;
  detail?: string;
}

function isKnownCode(code: unknown): code is ErrorCode {
  return typeof code === "string" && `error.${code}` in en;
}

export function toAppError(reason: unknown): AppError {
  if (typeof reason === "object" && reason !== null && "code" in reason && isKnownCode(reason.code)) {
    return reason as AppError;
  }
  return { code: "internal", detail: String(reason) };
}

export function describeError(t: Translator, error: AppError): string {
  const message = t(`error.${error.code}` as ErrorKey);
  return error.code === "internal" && error.detail ? `${message} (${error.detail})` : message;
}
