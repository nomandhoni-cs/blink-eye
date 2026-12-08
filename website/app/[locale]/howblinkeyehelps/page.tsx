import HowBlinkEyeWillHelp from "@/components/how-blink-eye-will-help";
import { routing } from "@/i18n/routing";
import type { Metadata } from "next";
import { getTranslations, setRequestLocale } from "next-intl/server";
import { pageAlternates } from "@/lib/seo";

export const dynamic = "force-static";
export const dynamicParams = false;

export function generateStaticParams() {
  return routing.locales.map((locale) => ({ locale }));
}
export const generateMetadata = async ({
  params,
}: {
  params: Promise<{ locale: string }>;
}): Promise<Metadata> => {
  try {
    const { locale } = await params;
    // Await getTranslations to fetch translations for the current locale
    const t = await getTranslations({ locale, namespace: "howBlinkEyeHelpsPage" });
    const appInfo = await getTranslations({ locale, namespace: "Metadata" });

    return {
      title: t("title") + " | " + appInfo("appName"),
      description: t("description"),
      alternates: pageAlternates(locale, "/howblinkeyehelps"),
      openGraph: {
        title: t("title") + " | " + appInfo("appName"),
        description: t("description"),
        type: "website",
      siteName: appInfo("appName"),
      },
    };
  } catch (e) {
    // Fallback metadata in case of errors
    return {
      title: "How Blink Eye Helps - Blink Eye",
      description: "Learn how Blink Eye helps you stay focused and productive.",
    };
  }
};
const HowBlinkEyeHelpsPage = async ({
  params,
}: {
  params: Promise<{ locale: string }>;
}) => {
  const { locale } = await params;
  setRequestLocale(locale);
  return (
    <>
      <HowBlinkEyeWillHelp />
    </>
  );
};

export default HowBlinkEyeHelpsPage;
