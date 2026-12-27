import { SITE_URL } from "@/lib/seo";

export const SchemaOrg = ({ locale }: { locale: string }) => {
  return (
    <script
      type="application/ld+json"
      dangerouslySetInnerHTML={{
        // Escape "<" so a value containing "</script>" cannot break out
        // of the JSON-LD block (React Doctor: unsafe-json-in-html).
        __html: JSON.stringify({
          "@context": "https://schema.org",
          "@type": "WebSite",
          "url": `${SITE_URL}/${locale}`,
          "name": "Blink Eye",
          "inLanguage": locale,
          "alternateName": locale === "en" ? "Blink Eye - Eye Care Timer" : "Blink Eye - Temporizador para el cuidado de los ojos",
        }).replace(/</g, "\\u003c"),
      }}
    />
  );
}; 