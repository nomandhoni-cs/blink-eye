import { routing } from "@/i18n/routing";
import type { MetadataRoute } from "next";
import { getAllPosts } from "@/lib/api";
import { getReleases } from "@/lib/releases";
import { absoluteUrl, pageAlternates } from "@/lib/seo";

export const dynamic = "force-static";

// Routes with locale-specific copy. Blog and release notes are intentionally
// excluded here because their source content is English-only.
const localizedRoutes = [
  "",
  "/goodbye",
  "/about",
  "/features",
  "/download",
  "/howtouse",
  "/contribute",
  "/privacy",
  "/pricing",
  "/howblinkeyehelps",
];

export default async function sitemap(): Promise<MetadataRoute.Sitemap> {
  const [releases, posts] = await Promise.all([getReleases(), getAllPosts()]);

  // Each translated page lists its language alternates, matching the hreflang
  // tags on the page itself. Without this the sitemap only advertises one
  // locale at a time and crawlers keep rediscovering the rest on their own.
  const localizedPages: MetadataRoute.Sitemap = routing.locales.flatMap((locale) =>
    localizedRoutes.map((route) => {
      const alternates = pageAlternates(locale, route || "/");

      return {
        url: alternates.canonical,
        alternates: { languages: alternates.languages },
      };
    }),
  );

  const latestPostDate = posts.reduce<Date | undefined>((latest, post) => {
    const modified = new Date(post.dateModified || post.date);
    return !latest || modified > latest ? modified : latest;
  }, undefined);
  const latestReleaseDate = releases.reduce<Date | undefined>((latest, release) => {
    const published = new Date(release.published_at);
    return !latest || published > latest ? published : latest;
  }, undefined);

  const englishContentPages: MetadataRoute.Sitemap = [
    {
      url: absoluteUrl("/en/blogs"),
      ...(latestPostDate ? { lastModified: latestPostDate } : {}),
    },
    {
      url: absoluteUrl("/en/changelog"),
      ...(latestReleaseDate ? { lastModified: latestReleaseDate } : {}),
    },
  ];

  const postRoutes: MetadataRoute.Sitemap = posts.map((post) => ({
    url: absoluteUrl(`/en/posts/${post.slug}`),
    lastModified: new Date(post.dateModified || post.date),
  }));

  const releaseRoutes: MetadataRoute.Sitemap = releases.map((release) => ({
    url: absoluteUrl(`/en/changelog/release/${release.tag_name}`),
    lastModified: new Date(release.published_at),
  }));

  return [...localizedPages, ...englishContentPages, ...postRoutes, ...releaseRoutes];
}
