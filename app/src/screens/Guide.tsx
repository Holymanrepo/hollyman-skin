import { Badge, Card } from "../components/ui";
import { useI18n } from "../i18n";

/**
 * The Update & Usage Guide shown in the app.
 *
 * All text comes from the `guide` block of the active language, so the same
 * three sections exist in all 7 languages. When a release changes the steps,
 * update `docs/UPDATE-BOOKLET.md` and every `guide` block together.
 */
export function Guide() {
  const { t } = useI18n();
  const g = t.guide;

  return (
    <div className="scroll-area min-h-0 flex-1 px-5 py-6 sm:px-8 md:px-10 md:py-8">
      <div className="mx-auto max-w-[840px]">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <h1 className="title">{g.title}</h1>
          <div className="flex items-center gap-2">
            <Badge className="bg-primary/15 text-primary">{g.version}</Badge>
            <span className="text-[12px] text-text-faint">{g.updated}</span>
          </div>
        </div>
        <p className="mt-2 text-text-soft">{g.intro}</p>

        <div className="mt-6 space-y-4">
          <Card>
            <h2 className="card-title">{g.sections.updates.title}</h2>
            <div className="mt-3 space-y-3">
              {g.sections.updates.items.map((item) => (
                <div key={item.title}>
                  <p className="font-semibold text-text">{item.title}</p>
                  <p className="mt-0.5 text-[13px] text-text-soft">{item.body}</p>
                </div>
              ))}
            </div>
          </Card>

          <Card>
            <h2 className="card-title">{g.sections.updating.title}</h2>
            <ol className="mt-3 list-decimal space-y-1.5 pl-5 text-[13px] text-text-soft">
              {g.sections.updating.steps.map((step, index) => (
                <li key={index}>{step}</li>
              ))}
            </ol>
            <p className="mt-3 rounded-button bg-surface-raised p-3 text-[12px] text-text-soft">
              {g.sections.updating.after}
            </p>
          </Card>

          <Card>
            <h2 className="card-title">{g.sections.backups.title}</h2>
            <div className="mt-3 space-y-3">
              {g.sections.backups.items.map((item) => (
                <div key={item.title}>
                  <p className="font-semibold text-text">{item.title}</p>
                  <p className="mt-0.5 text-[13px] text-text-soft">{item.body}</p>
                </div>
              ))}
            </div>
            <ol className="mt-4 list-decimal space-y-1.5 pl-5 text-[13px] text-text-soft">
              {g.sections.backups.steps.map((step, index) => (
                <li key={index}>{step}</li>
              ))}
            </ol>
          </Card>

          <Card>
            <h2 className="card-title">{g.future.title}</h2>
            <p className="mt-1 text-text-soft">{g.future.body}</p>
          </Card>
        </div>
      </div>
    </div>
  );
}
