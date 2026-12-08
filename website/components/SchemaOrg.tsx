import { CONFIG } from "@/configs/site";
import { SITE_URL } from "@/lib/seo";

/**
 * Site wide identity for search engines.
 *
 * Google reads the site name from a `WebSite` entity (name plus url), then
 * falls back to `og:site_name` and the homepage title. Without this block the
 * only signal was `og:site_name`, which several pages dropped when they
 * replaced the layout's Open Graph object.
 */
export const SchemaOrg = ({ locale }: { locale: string }) => {
  const graph = {
    "@context": "https://schema.org",
    "@graph": [
      {
        "@type": "WebSite",
        "@id": `${SITE_URL}/#website`,
        url: SITE_URL,
        name: "Blink Eye",
        alternateName: ["Blink Eye app", "blinkeye"],
        inLanguage: locale,
        publisher: { "@id": `${SITE_URL}/#organization` },
      },
      {
        "@type": "Organization",
        "@id": `${SITE_URL}/#organization`,
        name: "Blink Eye",
        url: SITE_URL,
        logo: {
          "@type": "ImageObject",
          url: `${SITE_URL}/logo.png`,
        },
        sameAs: [CONFIG.github, CONFIG.twitter, CONFIG.linkedin, CONFIG.discord],
      },
    ],
  };

  return (
    <script
      type="application/ld+json"
      dangerouslySetInnerHTML={{
        __html: JSON.stringify(graph).replace(/</g, "\\u003c"),
      }}
    />
  );
};
