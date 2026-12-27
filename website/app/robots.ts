import { SEO } from "@/configs/seo";
import { MetadataRoute } from "next";

export const dynamic = "force-static";

export default function robots(): MetadataRoute.Robots {
  return {
    rules: [
      {
        userAgent: "*",
        allow: "/",
        // Build assets and duplicated slash URLs are not pages. They were being
        // crawled as "crawled, currently not indexed" and as duplicate URLs,
        // which wasted crawl budget on routes that can never rank.
        disallow: ["/_next/", "/*//"],
      },
      // Keep the public pages explicitly crawlable for major answer/search bots.
      { userAgent: "OAI-SearchBot", allow: "/", disallow: ["/_next/", "/*//"] },
      { userAgent: "Claude-SearchBot", allow: "/", disallow: ["/_next/", "/*//"] },
      { userAgent: "PerplexityBot", allow: "/", disallow: ["/_next/", "/*//"] },
      { userAgent: "GPTBot", allow: "/", disallow: ["/_next/", "/*//"] },
      { userAgent: "Google-Extended", allow: "/" },
    ],
    sitemap: `${SEO.url}/sitemap.xml`,
  };
}
