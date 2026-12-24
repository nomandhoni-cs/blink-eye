import DownloadApp from "@/components/DownloadApp";
import { FeatureGrid } from "@/components/features";
import OpenSource from "@/components/open-source";
import PricingSection from "@/components/pricing-section";
import HowBlinkEyeWillHelp from "@/components/how-blink-eye-will-help";
import FeatureShowcase from "@/components/FeaturesShowcase";
import HeroSection from "@/components/HeroSection";
import Blogs from "@/components/Blogs";
import { fetchGithubStats } from "@/utils/fetch-github-release";
import { routing } from "@/i18n/routing";
import TimerDemo from "@/components/TimerDemo";
import Command from "@/components/Command";
import CompanyLogos from "@/components/CompanyLogos";
import type { Metadata } from "next";
import { getTranslations } from "next-intl/server";
import { SEO } from "@/configs/seo";
import { pageAlternates } from "@/lib/seo";

export const dynamic = "force-static";
export const dynamicParams = false;

export function generateStaticParams() {
  return routing.locales.map((locale) => ({ locale }));
}

// The homepage is generated once per locale, so it states its own canonical
// URL and language alternates instead of inheriting the layout defaults.
export async function generateMetadata({
  params,
}: {
  params: Promise<{ locale: string }>;
}): Promise<Metadata> {
  const { locale } = await params;
  const t = await getTranslations({ locale, namespace: "Metadata" });
  const alternates = pageAlternates(locale);
  const title = `${t("appName")} - ${t("title")}`;

  return {
    title,
    description: t("description"),
    alternates,
    openGraph: {
      title,
      description: t("description"),
      url: alternates.canonical,
      siteName: t("appName"),
      locale,
      type: "website",
      images: [{ url: SEO.thumb, width: 1280, height: 720, alt: title }],
    },
  };
}

const RootPage = async () => {
  const { latestRelease, tagName, totalDownloads } = await fetchGithubStats();

  return (
    <div className="w-full">
      {/* Hero Section - Full width, handles its own container */}
      <HeroSection />
      <div className="flex flex-col space-y-12">
        {/* Download & Install Group */}
        <div className="flex flex-col space-y-8 pt-16">
          <DownloadApp latestRelease={latestRelease} />
          <Command tagName={tagName} totalDownloads={totalDownloads} />
        </div>

        {/* Timer Demo */}
        <TimerDemo />

        {/* Where our users work */}
        <CompanyLogos />

        {/* Features */}
        <FeatureGrid />

        {/* Pricing */}
        <PricingSection />

        {/* Feature Showcase */}
        <FeatureShowcase />

        {/* How It Helps */}
        <HowBlinkEyeWillHelp />

        {/* Blogs */}
        <Blogs />

        {/* Open Source */}
        <OpenSource />
      </div>
    </div>
  );
};

export default RootPage;