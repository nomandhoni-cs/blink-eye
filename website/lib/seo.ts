import { SEO } from "@/configs/seo";
import { routing } from "@/i18n/routing";

/**
 * Absolute origin for the public site, without a trailing slash.
 *
 * Every canonical URL, hreflang alternate and sitemap entry is built from this
 * value so that the `www` host and the apex host always point at one URL.
 */
export const SITE_URL = SEO.url.replace(/\/+$/, "");

/** Join a site-relative path onto SITE_URL, collapsing duplicate slashes. */
export function absoluteUrl(path = "/"): string {
  const normalized = path.replace(/\/{2,}/g, "/").replace(/^\/+|\/+$/g, "");
  return normalized ? `${SITE_URL}/${normalized}` : SITE_URL;
}

/** Localised URL for a page that exists in every language. */
export function localizedUrl(locale: string, path = "/"): string {
  return absoluteUrl(`/${locale}/${path}`);
}

export type Alternates = {
  canonical: string;
  languages: Record<string, string>;
};

/**
 * Self-referential canonical plus hreflang alternates for translated pages.
 *
 * Search Console reports "duplicate without user-selected canonical" when a
 * page cannot say which URL is the original. Every translated page therefore
 * declares its own canonical and lists the other language versions, so
 * `/fr/features` and `/en/features` stop competing with each other.
 */
export function pageAlternates(locale: string, path = "/"): Alternates {
  const languages: Record<string, string> = {};

  for (const supportedLocale of routing.locales) {
    languages[supportedLocale] = localizedUrl(supportedLocale, path);
  }

  // x-default tells Google which version to serve when no language matches.
  languages["x-default"] = localizedUrl(routing.defaultLocale, path);

  return {
    canonical: localizedUrl(locale, path),
    languages,
  };
}

/**
 * Alternates for English-only content (blog posts, release notes).
 *
 * These routes are generated once under `/en` and never duplicated, so the
 * canonical and the only hreflang entry are the same URL.
 */
export function englishOnlyAlternates(path: string): Alternates {
  const canonical = absoluteUrl(`/en/${path}`);

  return {
    canonical,
    languages: {
      en: canonical,
      "x-default": canonical,
    },
  };
}
