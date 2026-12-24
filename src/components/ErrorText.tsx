import { describeError, type AppError } from "../lib/errors";
import { useTranslator } from "../lib/preferences";

export function ErrorText({ error, onRetry }: { error: AppError; onRetry?: () => void }) {
  const t = useTranslator();
  return (
    <span className="error-text" role="alert" title={error.detail}>
      {describeError(t, error)}{" "}
      {onRetry && (
        <button className="link-button retry" onClick={onRetry}>
          {t("common.retry")}
        </button>
      )}
    </span>
  );
}

export function ErrorBanner({ error }: { error: AppError | null }) {
  if (!error) return null;
  return (
    <div className="banner error">
      <ErrorText error={error} />
    </div>
  );
}
