import { useEffect, useState } from "react";
import { useI18n } from "../i18n";

export interface ToastItem {
  id: number;
  title: string;
  body?: string;
  action?: { label: string; onClick: () => void };
}

/** How long a toast stays before it dismisses itself. */
const TOAST_MS = 9000;

/**
 * Bottom-right announcement stack. Toasts never steal focus: they are
 * `role="status"` so the active language's text is read out politely, can be
 * dismissed by hand, and pause their own timer while hovered.
 */
export function ToastStack({ toasts, onDismiss }: { toasts: ToastItem[]; onDismiss: (id: number) => void }) {
  return (
    <div className="pointer-events-none fixed inset-x-4 bottom-4 z-50 flex flex-col items-end gap-2 sm:inset-x-auto sm:bottom-5 sm:right-5">
      {toasts.map((toast) => (
        <Toast key={toast.id} toast={toast} onDismiss={onDismiss} />
      ))}
    </div>
  );
}

function Toast({ toast, onDismiss }: { toast: ToastItem; onDismiss: (id: number) => void }) {
  const { t } = useI18n();
  const [paused, setPaused] = useState(false);
  const dismiss = () => onDismiss(toast.id);

  useEffect(() => {
    if (paused) return;
    const timer = window.setTimeout(() => onDismiss(toast.id), TOAST_MS);
    return () => window.clearTimeout(timer);
  }, [paused, toast.id, onDismiss]);

  return (
    <div
      role="status"
      aria-live="polite"
      onMouseEnter={() => setPaused(true)}
      onMouseLeave={() => setPaused(false)}
      className="pointer-events-auto relative w-full max-w-[400px] overflow-hidden rounded-card border border-line bg-surface-raised py-3.5 pl-5 pr-3.5 shadow-[0_18px_44px_rgba(0,0,0,0.55)] [animation:rise_220ms_ease-out]"
    >
      <span aria-hidden className="absolute inset-y-0 left-0 w-1 bg-primary" />
      <div className="flex items-start gap-3">
        <span aria-hidden className="mt-0.5 inline-flex h-8 w-8 shrink-0 items-center justify-center rounded-full bg-primary/15 text-primary">
          <svg width="18" height="18" viewBox="0 0 18 18" fill="currentColor" aria-hidden>
            <path d="M9 1.5 10.7 6.3 15.5 8 10.7 9.7 9 14.5 7.3 9.7 2.5 8 7.3 6.3 9 1.5Zm-5 9.5.8 2.2 2.2.8-2.2.8L4 17l-.8-2.2L1 14l2.2-.8L4 11Zm10 0 .8 2.2 2.2.8-2.2.8-.8 2.2-.8-2.2L11 14l2.2-.8.8-2.2Z" />
          </svg>
        </span>
        <div className="min-w-0 flex-1">
          <p className="text-[13px] font-semibold leading-snug text-text">{toast.title}</p>
          {toast.body && <p className="mt-1 text-[12.5px] leading-relaxed text-text-soft">{toast.body}</p>}
          {toast.action && (
            <button
              type="button"
              onClick={() => {
                toast.action?.onClick();
                dismiss();
              }}
              className="mt-2 inline-flex items-center gap-1 text-[12px] font-semibold text-primary transition-colors hover:text-text"
            >
              {toast.action.label}
              <svg width="12" height="12" viewBox="0 0 18 18" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" aria-hidden>
                <path d="M3 9h11M10 4.5 14.5 9 10 13.5" />
              </svg>
            </button>
          )}
        </div>
        <button
          type="button"
          onClick={dismiss}
          aria-label={t.common.dismiss}
          title={t.common.dismiss}
          className="inline-flex h-7 w-7 shrink-0 items-center justify-center rounded-full text-text-faint transition-colors hover:bg-fill hover:text-text"
        >
          <svg width="12" height="12" viewBox="0 0 12 12" fill="none" stroke="currentColor" strokeWidth="1.4" strokeLinecap="round" aria-hidden>
            <path d="m2.5 2.5 7 7M9.5 2.5l-7 7" />
          </svg>
        </button>
      </div>
    </div>
  );
}
