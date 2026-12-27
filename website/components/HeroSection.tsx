import Link from "next/link";
import { useTranslations } from "next-intl";
import Image from "next/image";
import { Popover, PopoverContent, PopoverTrigger } from "./ui/popover";
import { ExternalLink } from "lucide-react";
import GradientBackground from "./GradientBackground";

const HeroSection = () => {
  const t = useTranslations("HeroBanner");

  return (
    <section className="relative isolate w-full">
      {/* 
        Top gradient — pointer-events-none ensures it never blocks clicks
        -z-10 pushes it behind all content
      */}
      <div className="pointer-events-none absolute inset-0 -z-10 overflow-visible" aria-hidden="true">
        <GradientBackground
          position="top"
          rotate={30}
          fromColor="#ff80b5"
          toColor="#FE4C55"
        />
      </div>

      {/* Hero Content */}
      <div className="relative z-10 max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 pt-16 sm:pt-24 lg:pt-28 pb-16">
        <div className="flex flex-col items-center text-center space-y-8">
          {/* Badge: icon and open-source text in separate rectangles */}
          <div className="inline-flex items-stretch gap-3">
            <div className="inline-flex items-center justify-center rounded-2xl border bg-background/80 p-2.5 shadow-sm backdrop-blur-sm transition-colors hover:bg-muted/80">
              <Image
                src="/app-icon-light.webp"
                alt="Blink Eye logo"
                width={512}
                height={512}
                className="h-10 w-10 shrink-0 rounded-[24%] shadow-[0_4px_10px_-4px_rgba(15,18,25,0.35)] ring-1 ring-black/10 dark:hidden"
              />
              <Image
                src="/app-icon-dark.webp"
                alt="Blink Eye logo"
                width={512}
                height={512}
                className="hidden h-10 w-10 shrink-0 rounded-[24%] shadow-[0_4px_10px_-4px_rgba(0,0,0,0.6)] ring-1 ring-white/10 dark:block"
              />
            </div>
            <div className="inline-flex flex-col justify-center rounded-2xl border bg-background/80 px-4 py-2 text-left shadow-sm backdrop-blur-sm transition-colors hover:bg-muted/80">
              <span className="text-sm font-medium leading-snug text-muted-foreground">
                Introducing blinkeye
              </span>
              <span className="text-sm font-medium leading-snug text-muted-foreground">
                The Open Source
              </span>
            </div>
          </div>

          {/* Headline */}
          <div className="space-y-4">
            <h1 className="text-4xl sm:text-5xl md:text-6xl font-heading font-bold tracking-tight">
              {t("tagline")}
            </h1>
          </div>

          {/* Description */}
          <p className="text-lg text-muted-foreground max-w-5xl leading-relaxed text-balance">
            {t("span1")}{" "}
            <Popover>
              <PopoverTrigger asChild>
                <button
                  type="button"
                  className="inline-flex items-center gap-1 text-[#FE4C55] font-semibold hover:underline underline-offset-4 decoration-[#FE4C55]/40 transition-all cursor-pointer"
                >
                  {t("202020")}
                </button>
              </PopoverTrigger>
              <PopoverContent
                align="center"
                sideOffset={8}
                className="w-80 p-4 rounded-xl shadow-lg"
              >
                <div className="space-y-2">
                  <Link
                    href="https://www.aao.org/eye-health/tips-prevention/computer-usage"
                    target="_blank"
                    rel="noopener noreferrer"
                    className="inline-flex items-center gap-1.5 text-sm text-[#FE4C55] hover:underline underline-offset-2 mt-1 font-medium"
                  >
                    {t("institute")}
                    <ExternalLink className="w-3.5 h-3.5" />
                  </Link>
                </div>
              </PopoverContent>
            </Popover>{" "}
            {t("span2")}
          </p>

        </div>
      </div>

      {/* 
        Bottom gradient — pointer-events-none + -z-10
        This is the KEY fix: clicks pass straight through to buttons below
      */}
      <div className="pointer-events-none absolute inset-0 -z-10 overflow-visible" aria-hidden="true">
        <GradientBackground
          position="bottom"
          rotate={0}
          fromColor="#ff80b5"
          toColor="#9089fc"
        />
      </div>
    </section>
  );
};

export default HeroSection;