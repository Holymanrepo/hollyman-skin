import { useEffect, useState } from "react";
import { useI18n } from "../i18n";
import { api } from "../lib/api";
import type { StartupBoostStatus } from "../lib/types";
import { Badge, Button, Card } from "./ui";

/** Optional Faster Game Startup extra: enable or restore in one click. */
export function StartupBoostCard() {
  const { t } = useI18n();
  const [status, setStatus] = useState<StartupBoostStatus | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    void (async () => {
      try {
        setStatus(await (await api()).startupBoostStatus());
      } catch {
        // The card stays hidden when the engine cannot answer.
      }
    })();
  }, []);

  const toggle = async () => {
    if (!status) return;
    setBusy(true);
    setError(null);
    try {
      setStatus(await (await api()).setStartupBoost(!status.installed));
    } catch (cause) {
      // Surface the engine message instead of a silent no-op.
      setError(String(cause));
    } finally {
      setBusy(false);
    }
  };

  if (!status) return null;

  return (
    <Card>
      <div className="flex flex-wrap items-start justify-between gap-4">
        <div className="min-w-0 flex-1">
          <div className="flex items-center gap-2">
            <h2 className="card-title">{t.extras.startupTitle}</h2>
            <Badge className={status.installed ? "bg-positive/15 text-positive" : "bg-fill text-text-soft"}>
              {status.installed ? t.extras.startupOn : t.extras.startupOff}
            </Badge>
          </div>
          <p className="mt-1 text-text-soft">{t.extras.startupIntro}</p>
          {status.detail && <p className="mt-1 text-[12px] text-warning">{status.detail}</p>}
          {error && <p className="mt-1 text-[12px] text-warning">{error}</p>}
        </div>
        <Button
          size="sm"
          variant={status.installed ? "secondary" : "primary"}
          disabled={busy || !status.supported || (status.installed && !status.canRestore)}
          onClick={() => void toggle()}
        >
          {status.installed ? t.extras.startupRestore : t.extras.startupEnable}
        </Button>
      </div>
    </Card>
  );
}
