## Technologies Used in this website

- Radix
- Tailwind 
- Lucide icons
- Dark mode ready
- Storybook
- Biome
- Husky + lint-staged
- [shadcn/ui](https://ui.shadcn.com/) components

### Class Merging

The `cn` util handles conditional classes and class merging.

### Input

```ts
cn("px-2 bg-neutral-100 py-2 bg-neutral-200");
// Outputs `p-2 bg-neutral-200`
```

## Blog posts and release notes

The full standard for article structure, front matter, voice, FAQ, images and the pre-publish checklist lives in [BLOG_STANDARD.md](./BLOG_STANDARD.md). Read that first, then come back here for the build details.

Blog posts live in `_posts/*.md` and use YAML front matter for their metadata. Add a Markdown file there, then run the website build; the post is statically generated at `/en/posts/<filename>` and appears in the blog listings. Blog articles and GitHub release notes are English-only, so they are published once under `/en` rather than duplicated under every translated locale. Localized homepages link to the canonical English content. The sitemap follows the same rule.

Each post automatically gets a product promotion card at the end. Customize it in that post's front matter, or set `promotion: false` to omit it:

```yaml
promotion:
  title: "Take healthier breaks from your screen"
  description: "Blink Eye reminds you to take regular breaks on Windows, macOS, and Linux."
  buttonText: "Download Blink Eye"
  buttonHref: "/en/download"
```

Omit `promotion` to use the default Blink Eye download card.

Posts can also declare a question and answer list. The post page renders these itself as a collapsible FAQ (plain `<details>` elements, first answer open, section heading `FAQ`), so the answers exist in the HTML for crawlers and no JavaScript is required. Do not repeat the same questions in the Markdown body. Each entry is emitted as `FAQPage` structured data as well:

```yaml
faq:
  - question: "Is Stretchly free?"
    answer: "Stretchly is free and open source, with no paid tier."
```

Each post page also publishes `BlogPosting` and `BreadcrumbList` structured data, a self-referential canonical URL and a `keywords` meta tag taken from the front matter. Keep `excerpt` under about 155 characters so it works as a search snippet. Release metadata and release-specific pages share the build-cached GitHub fetch helpers in `lib/releases.ts`; the static export updates them on the next build.

## License

Licensed under the [MIT license](https://github.com/shadcn/ui/blob/main/LICENSE.md).
