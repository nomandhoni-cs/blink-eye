"use client";

import { useRef, useState } from "react";
import { flushSync } from "react-dom";
import { ChevronDown, ChevronUp, Pause, Play } from "lucide-react";
import { COMPANIES } from "@/configs/companies";

type Company = (typeof COMPANIES)[number];

const half = Math.ceil(COMPANIES.length / 2);
const ROWS = [COMPANIES.slice(0, half), COMPANIES.slice(half)];

const controlClass =
  "inline-flex items-center gap-2 rounded-full border border-border bg-background px-5 py-2.5 text-sm font-semibold transition-colors hover:border-[#FE4C55] focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[#FE4C55]";

function Tile({ name, logo, url, tall, dark }: Company) {
  return (
    // White tile so brand colours stay legible; navy for white logos
    <a
      href={url}
      target="_blank"
      rel="noopener noreferrer nofollow"
      className={`${dark ? "bg-[#152544]" : "bg-white"} flex h-20 w-full items-center justify-center rounded-xl border border-border px-6 transition-colors hover:border-[#FE4C55] focus-visible:outline-2 focus-visible:-outline-offset-4 focus-visible:outline-[#FE4C55]`}
    >
      <img
        src={`/companies/${logo}`}
        alt={name}
        className={`${tall ? "h-16" : "h-10"} w-full object-contain`}
      />
    </a>
  );
}

function Row({ items }: { items: Company[] }) {
  return (
    <ul className="flex shrink-0 gap-4 pr-4">
      {items.map((company) => (
        <li key={company.name} className="w-44 shrink-0">
          <Tile {...company} />
        </li>
      ))}
    </ul>
  );
}

const EASE_OUT = "cubic-bezier(0.22, 1, 0.36, 1)";

// Only transform and opacity are animated on the logos, so the browser can do
// it on the compositor. The stage height is the single layout animation
const LEAVE_GRID: Keyframe[] = [
  { opacity: 1, transform: "scale(1)" },
  { opacity: 0, transform: "scale(1.04)" },
];
const LEAVE_MARQUEE: Keyframe[] = [
  { opacity: 1, transform: "scale(1)" },
  { opacity: 0, transform: "scale(0.96)" },
];
const tileEnter: Keyframe[] = [
  { opacity: 0, transform: "translate3d(0, 28px, 0) scale(0.92)" },
  { opacity: 1, transform: "translate3d(0, 0, 0) scale(1)" },
];
const rowEnter = (from: number): Keyframe[] => [
  { opacity: 0, transform: `translate3d(${from}px, 0, 0)` },
  { opacity: 1, transform: "translate3d(0, 0, 0)" },
];

export default function CompanyLogos() {
  const [expanded, setExpanded] = useState(false);
  const [paused, setPaused] = useState(false);
  const sectionRef = useRef<HTMLElement>(null);
  const busy = useRef(false);
  const stageRef = useRef<HTMLDivElement>(null);

  async function toggle() {
    const section = sectionRef.current;
    const stage = stageRef.current;
    if (!section || !stage || busy.current) return;
    const opening = !expanded;

    const swap = () => {
      flushSync(() => setExpanded(opening));
      // Collapsing from far down the grid would leave the reader below the section
      if (!opening && section.getBoundingClientRect().top < 0) {
        section.scrollIntoView({ behavior: "instant" });
      }
    };

    if (window.matchMedia("(prefers-reduced-motion: reduce)").matches) {
      swap();
      return;
    }

    busy.current = true;
    const from = stage.offsetHeight;
    // Both views stay mounted: building them mid-animation drops frames
    const [marqueeView, gridView] = stage.children;
    const entering = opening ? gridView : marqueeView;
    const leaving = (opening ? marqueeView : gridView).animate(
      opening ? LEAVE_MARQUEE : LEAVE_GRID,
      { duration: 180, easing: "ease-in", fill: "forwards" },
    );
    await leaving.finished;

    stage.style.overflow = "clip";
    swap();
    leaving.cancel();

    const height = stage.animate(
      [{ height: `${from}px` }, { height: `${stage.offsetHeight}px` }],
      { duration: 650, easing: EASE_OUT },
    );
    entering.querySelectorAll<HTMLElement>("[data-enter]").forEach((el, index) => {
      el.animate(opening ? tileEnter : rowEnter(index % 2 ? -120 : 120), {
        duration: opening ? 520 : 700,
        delay: opening ? Math.min(index * 9, 320) : index * 60,
        easing: EASE_OUT,
        fill: "backwards",
      });
    });

    await height.finished;
    stage.style.overflow = "";
    busy.current = false;
  }

  return (
    <section ref={sectionRef} className="w-full scroll-mt-24 py-6" aria-labelledby="company-logos-title">
      <h2
        id="company-logos-title"
        className="px-4 text-center font-heading text-3xl leading-[1.1] md:text-5xl"
      >
        Used by people at
      </h2>

      <div id="company-logos" ref={stageRef}>
        <div className={`pt-10 ${expanded ? "hidden" : ""}`}>
          <div className="flex flex-col gap-4 [mask-image:linear-gradient(to_right,transparent,black_8%,black_92%,transparent)]">
            {ROWS.map((items, index) => (
              <div
                key={index}
                data-enter
                className="flex overflow-hidden motion-reduce:overflow-x-auto"
              >
                <div
                  className={`logo-marquee flex w-max ${index ? "logo-marquee-reverse" : ""} ${paused ? "logo-marquee-paused" : ""}`}
                >
                  <Row items={items} />
                  {/* Second copy makes the loop seamless */}
                  <div aria-hidden="true" inert className="flex motion-reduce:hidden">
                    <Row items={items} />
                  </div>
                </div>
              </div>
            ))}
          </div>
          {/* Blurred top half of a third row, hinting at the rest */}
          <div
            data-enter
            aria-hidden="true"
            inert
            className="mt-4 flex h-10 justify-center overflow-hidden blur-[3px] [mask-image:linear-gradient(to_bottom,black,transparent)]"
          >
            <Row items={COMPANIES.slice(4, 16)} />
          </div>
        </div>
        {/* Same width as the feature grid below */}
          <ul
            className={`mx-auto max-w-6xl flex-wrap justify-center gap-4 px-4 pt-10 pb-14 xl:px-0 ${expanded ? "flex" : "hidden"}`}
          >
            {COMPANIES.map((company) => (
              <li
                key={company.name}
                data-enter
                className="w-[calc(50%-0.5rem)] sm:w-[calc((100%-2rem)/3)] md:w-[calc((100%-3rem)/4)] lg:w-[calc((100%-5rem)/6)]"
              >
                <Tile {...company} />
              </li>
            ))}
          </ul>
      </div>

      <div className="relative -mt-6 flex justify-center gap-3">
        <button
          type="button"
          className={controlClass}
          aria-expanded={expanded}
          aria-controls="company-logos"
          onClick={toggle}
        >
          {expanded ? "Show less" : "See all"}
          {expanded ? <ChevronUp className="h-4 w-4" /> : <ChevronDown className="h-4 w-4" />}
        </button>
        {!expanded && (
          <button
            type="button"
            className={`${controlClass} motion-reduce:hidden`}
            aria-label={paused ? "Play logo animation" : "Pause logo animation"}
            onClick={() => setPaused((value) => !value)}
          >
            {paused ? <Play className="h-4 w-4" /> : <Pause className="h-4 w-4" />}
          </button>
        )}
      </div>

      <p className="mx-auto mt-6 max-w-2xl px-4 text-center text-xs text-muted-foreground">
        Based on the email domains of Blink Eye sign-ups. All logos are trademarks of
        their owners and do not imply endorsement.
      </p>
    </section>
  );
}
