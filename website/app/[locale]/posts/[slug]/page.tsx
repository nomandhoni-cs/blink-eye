import { Metadata } from "next";
import { notFound } from "next/navigation";
import { getAllPosts, getPostBySlug } from "@/lib/api";
import markdownToHtml from "@/lib/markdownToHtml";
import Container from "@/app/_components/container";
import Header from "@/app/_components/header";
import { PostBody } from "@/app/_components/post-body";
import { PostHeader } from "@/app/_components/post-header";
import { getTranslations, setRequestLocale } from "next-intl/server";
import { SEO } from "@/configs/seo";
import { PostPromotion } from "@/app/_components/post-promotion";
import readingTime from "reading-time";
import { extractToc } from "@/lib/toc";
import { TableOfContents } from "@/app/_components/table-of-contents";
import { SidebarPromotion } from "@/app/_components/sidebar-promotion";
import { PostFaq } from "@/app/_components/post-faq";
import { getReleases } from "@/lib/releases";
import { getDownloadLinks } from "@/utils/getReleaseData";
import { englishOnlyAlternates } from "@/lib/seo";

function removeLeadingH1(markdown: string) {
  const lines = markdown.split(/\r?\n/);
  let firstContentLine = 0;

  while (firstContentLine < lines.length && !lines[firstContentLine].trim()) {
    firstContentLine += 1;
  }

  if (/^#\s+/.test(lines[firstContentLine] || "")) {
    lines.splice(firstContentLine, 1);
    while (firstContentLine < lines.length && !lines[firstContentLine].trim()) {
      lines.splice(firstContentLine, 1);
    }
  }

  return lines.join("\n");
}

export default async function Post(props: Params) {
  const params = await props.params;
  const { locale, slug } = params;
  setRequestLocale(locale);
  const post = getPostBySlug(slug);

  if (!post) {
    return notFound();
  }

  const latestRelease = (await getReleases())[0];
  const downloadLinks = getDownloadLinks(latestRelease?.assets ?? []);

  // The page title is already rendered as the article's H1. Remove an optional
  // leading Markdown H1 from the body so the document has one clear main title.
  const articleMarkdown = removeLeadingH1(post.content || "");
  const content = await markdownToHtml(articleMarkdown);
  const stats = readingTime(articleMarkdown);
  // The FAQ lives in front matter, so the table of contents gets its entry
  // from here instead of from a markdown heading.
  const toc = post.faq?.length
    ? [...extractToc(articleMarkdown), { id: "faq", text: "FAQ", level: 2 }]
    : extractToc(articleMarkdown);
  const canonicalUrl = englishOnlyAlternates(`posts/${post.slug}`).canonical;

  // BlogPosting data mirrors the visible article and helps crawlers identify
  // the canonical URL, author, publisher, publication date, and lead image.
  const jsonLd = {
    "@context": "https://schema.org",
    "@type": "BlogPosting",
    "mainEntityOfPage": {
      "@type": "WebPage",
      "@id": canonicalUrl,
    },
    headline: post.title,
    description: post.excerpt,
    image: [new URL(post.ogImage.url, SEO.url).toString()],
    datePublished: post.date,
    ...(post.dateModified ? { dateModified: post.dateModified } : {}),
    author: {
      "@type": "Person",
      name: post.author.name,
      image: post.author.picture,
    },
    publisher: {
      "@type": "Organization",
      name: "Blink Eye",
      url: SEO.url,
      logo: {
        "@type": "ImageObject",
        url: `${SEO.url}/logo.png`,
      },
    },
    ...(post.keywords
      ? {
          keywords: Array.isArray(post.keywords)
            ? post.keywords.join(", ")
            : post.keywords,
        }
      : {}),
  };

  // A breadcrumb trail gives search and answer engines a plain path back to
  // the blog index and the homepage.
  const breadcrumbLd = {
    "@context": "https://schema.org",
    "@type": "BreadcrumbList",
    itemListElement: [
      { "@type": "ListItem", position: 1, name: "Home", item: `${SEO.url}/en` },
      { "@type": "ListItem", position: 2, name: "Blog", item: `${SEO.url}/en/blogs` },
      { "@type": "ListItem", position: 3, name: post.title, item: canonicalUrl },
    ],
  };

  // Question and answer pairs are declared in the post front matter so the
  // visible FAQ and the structured data can never drift apart.
  const faqLd = post.faq?.length
    ? {
        "@context": "https://schema.org",
        "@type": "FAQPage",
        mainEntity: post.faq.map((entry) => ({
          "@type": "Question",
          name: entry.question,
          acceptedAnswer: { "@type": "Answer", text: entry.answer },
        })),
      }
    : null;

  const structuredData = [jsonLd, breadcrumbLd, ...(faqLd ? [faqLd] : [])];
  const jsonLdText = JSON.stringify(structuredData).replace(/</g, "\\u003c");

  return (
    <main className="min-h-screen">
      <script
        type="application/ld+json"
        dangerouslySetInnerHTML={{ __html: jsonLdText }}
      />

      <Container>
        <Header />
        
        {/* Layout with sticky sidebar on desktop */}
        <div className="flex flex-col xl:flex-row xl:justify-center gap-16 pt-8 pb-24">
          <article className="w-full max-w-3xl min-w-0">
            <PostHeader
              title={post.title}
              coverImage={post.coverImage}
              date={post.date}
              author={post.author}
              readingTime={stats.text}
            />
            
            {/* Mobile TOC: shown before the body */}
            <div className="xl:hidden">
              <TableOfContents entries={toc} mobile={true} />
            </div>

            <PostBody content={content} />
            {post.faq?.length ? <PostFaq entries={post.faq} /> : null}
            <PostPromotion promotion={post.promotion} downloads={downloadLinks} />
          </article>

          {/* Desktop TOC: sticky sidebar */}
          <aside className="hidden xl:block w-72 shrink-0">
            <div className="sticky top-24 max-h-[calc(100vh-7rem)] overflow-y-auto pr-1">
              <TableOfContents entries={toc} />
              <SidebarPromotion />
            </div>
          </aside>
        </div>
      </Container>
    </main>
  );
}

type Params = {
  params: Promise<{
    locale: string;
    slug: string;
  }>;
};

export async function generateMetadata(props: Params): Promise<Metadata> {
  const params = await props.params;
  const post = getPostBySlug(params.slug);

  if (!post) {
    return notFound();
  }

  const t = await getTranslations({
    locale: "en",
    namespace: "Metadata",
  });
  const title = `${post.title} | ${t("appName")}`;
  const alternates = englishOnlyAlternates(`posts/${post.slug}`);
  const canonicalUrl = alternates.canonical;
  const keywords = Array.isArray(post.keywords)
    ? post.keywords
    : post.keywords
      ? [post.keywords]
      : undefined;

  return {
    title,
    description: post.excerpt,
    keywords,
    alternates,
    openGraph: {
      type: "article",
      title,
      description: post.excerpt,
      images: [{ url: new URL(post.ogImage.url, SEO.url).toString(), alt: post.title }],
      siteName: t("appName"),
      url: canonicalUrl,
      publishedTime: post.date,
      ...(post.dateModified ? { modifiedTime: post.dateModified } : {}),
      authors: [post.author.name],
    },
    twitter: {
      card: "summary_large_image",
      title,
      description: post.excerpt,
      images: [new URL(post.ogImage.url, SEO.url).toString()],
    },
  };
}

// Blog content is authored in English, so create one canonical route per post.
export async function generateStaticParams() {
  return getAllPosts().map((post) => ({
    locale: "en",
    slug: post.slug,
  }));
}

export const dynamic = "force-static";
export const dynamicParams = false;
