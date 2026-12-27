import { ChevronDown } from "lucide-react";
import type { Post } from "@/interfaces/post";

type Props = {
  entries: NonNullable<Post["faq"]>;
};

/**
 * Collapsible FAQ rendered from the post front matter.
 *
 * Plain `<details>` elements are used on purpose: they work without JavaScript,
 * the answers stay in the served HTML so crawlers and answer engines can read
 * them, and the first question is open so the section never looks empty. The
 * same entries are emitted as FAQPage structured data in the post page.
 */
export function PostFaq({ entries }: Props) {
  if (entries.length === 0) return null;

  return (
    <section aria-labelledby="faq" className="mt-16 border-t border-border pt-10">
      <h2
        id="faq"
        className="font-heading text-3xl font-bold tracking-tight text-foreground sm:text-4xl"
      >
        FAQ
      </h2>
      <p className="mt-3 text-base text-muted-foreground">
        Short answers to the questions people ask before switching break
        reminders. Pick a question to open it.
      </p>

      <div className="mt-6 divide-y divide-border overflow-hidden rounded-2xl border border-border bg-card/40">
        {entries.map((entry, index) => (
          <details
            key={entry.question}
            open={index === 0}
            className="group px-5 sm:px-6"
          >
            <summary className="flex cursor-pointer list-none items-start justify-between gap-4 py-5 [&::-webkit-details-marker]:hidden">
              <h3 className="font-heading text-lg font-semibold leading-snug text-foreground transition-colors group-hover:text-[#FE4C55]">
                {entry.question}
              </h3>
              <ChevronDown
                aria-hidden="true"
                className="mt-1 h-5 w-5 shrink-0 text-muted-foreground transition-transform duration-200 group-open:rotate-180"
              />
            </summary>
            <p className="pb-5 pr-8 text-base leading-7 text-foreground/90">
              {entry.answer}
            </p>
          </details>
        ))}
      </div>
    </section>
  );
}
