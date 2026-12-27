import Link from "next/link";

/**
 * Fallback 404 for static export.
 *
 * The root layout is a fragment, so this page supplies its own document shell.
 * The HTTP status stays 404, which lets Google drop removed release and blog
 * URLs instead of retrying them as soft 404s. The links below give anyone who
 * lands here a way back into the site.
 */
export const metadata = {
  title: "Page not found | Blink Eye",
  robots: { index: false, follow: true },
};

const links = [
  { href: "/en", label: "Home" },
  { href: "/en/download", label: "Download Blink Eye" },
  { href: "/en/features", label: "Features" },
  { href: "/en/blogs", label: "Blog" },
  { href: "/en/pricing", label: "Pricing" },
];

export default function NotFound() {
  return (
    <html lang="en">
      <body className="min-h-screen bg-background font-sans antialiased">
        <main className="mx-auto flex min-h-screen max-w-2xl flex-col justify-center px-6 py-24">
          <p className="text-sm font-semibold uppercase tracking-widest text-[#FE4C55]">
            404
          </p>
          <h1 className="mt-4 font-heading text-4xl font-bold tracking-tight sm:text-5xl">
            This page is not here
          </h1>
          <p className="mt-4 text-base text-muted-foreground">
            The link may be old, or the page may have moved. Older release notes
            and blog posts live under their English URLs only.
          </p>
          <ul className="mt-8 flex flex-wrap gap-3">
            {links.map((link) => (
              <li key={link.href}>
                <Link
                  href={link.href}
                  className="inline-flex items-center rounded-full border border-border px-4 py-2 text-sm font-medium transition-colors hover:border-[#FE4C55] hover:text-[#FE4C55]"
                >
                  {link.label}
                </Link>
              </li>
            ))}
          </ul>
        </main>
      </body>
    </html>
  );
}
