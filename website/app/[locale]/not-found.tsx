import Link from "next/link";

/**
 * 404 shown inside a locale segment, for example a blog post or release note
 * that only exists in English. It keeps the site header and footer because it
 * renders inside the locale layout.
 */
const links = [
  { href: "/en", label: "English home" },
  { href: "/en/download", label: "Download" },
  { href: "/en/blogs", label: "Blog" },
];

export default function LocaleNotFound() {
  return (
    <main className="mx-auto flex min-h-[60vh] max-w-2xl flex-col justify-center px-6 py-24">
      <p className="text-sm font-semibold uppercase tracking-widest text-[#FE4C55]">
        404
      </p>
      <h1 className="mt-4 font-heading text-3xl font-bold tracking-tight sm:text-4xl">
        This page is not here
      </h1>
      <p className="mt-4 text-base text-muted-foreground">
        Blog posts and release notes are published in English only, so they live
        under the /en URLs. The translated pages cover the homepage, features,
        download, pricing and the other main sections.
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
  );
}
