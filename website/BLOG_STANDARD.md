# Blog standard

Every article under `website/_posts/` follows this file. It exists so a new post
looks and ranks like the others without anyone having to remember the rules.
`AGENTS.md` points here, so assistants follow it too.

---

## 1. Where things live

| What | Where |
| --- | --- |
| Article source | `website/_posts/<slug>.md` |
| URL | `https://blinkeye.app/en/posts/<slug>` |
| Cover and inline images | `website/public/blogs-banner/` |
| Collapsible FAQ | `website/app/_components/post-faq.tsx` |
| Post template | `website/app/[locale]/posts/[slug]/page.tsx` |
| Blog index | `website/app/[locale]/blogs/page.tsx` |

Blog content is English only. Posts are generated once under `/en`, never
duplicated per locale, and every post declares that as its canonical URL
automatically. Do not add locale routes for articles.

**Slug rules:** lowercase, hyphens, 3 to 6 words, the search phrase first.
`blinkeye-vs-stretchly`, not `Blink-Eye-Vs-Stretchly-Comparison-2026`.

---

## 2. Front matter

Copy this block and fill it in. `title`, `excerpt`, `keywords`, `coverImage`,
`date`, `author` and `ogImage` are required. Everything else is optional.

```yaml
---
title: "Blink Eye vs Stretchly: Which Break Reminder Fits Your Workday"
excerpt: "One or two sentences, at most 155 characters, written as the search result you want to see."
keywords:
  - primary keyword
  - secondary keyword
  - long tail phrase
coverImage: "/blogs-banner/my-post-cover.jpg"
date: "2026-12-08T09:00:00Z"
dateModified: "2026-12-08T09:00:00Z"
author:
  name: Dhoni Labs
  picture: "https://p2myfh92qq.ufs.sh/f/93hqarYp4cDdZT8ddjm1DAJj4rLcIU0t8PKSXMxTZOyQYdbC"
ogImage:
  url: "/blogs-banner/my-post-cover.jpg"
promotion:
  title: "Try Blink Eye on your own screen"
  description: "One sentence about what the reader gets."
  buttonText: "Download Blink Eye"
  buttonHref: "/en/download"
faq:
  - question: "A question people actually search for?"
    answer: "A direct answer of 40 to 60 words that can stand alone in a search result."
---
```

| Field | Rules |
| --- | --- |
| `title` | 50 to 60 characters. Include the phrase people search, not a pun. |
| `excerpt` | Max 155 characters. This becomes the meta description and the blog card text. |
| `keywords` | YAML list, 6 to 10 entries, from broad to specific. Never a comma string. |
| `coverImage` | Path under `/blogs-banner/`, JPG, 1600px wide, under 300 KB. |
| `date` | ISO 8601 with time and `Z`. |
| `dateModified` | Add when you make a substantive edit after publishing. |
| `ogImage.url` | Often the same file as `coverImage`. Must be 1200x630 or wider. |
| `promotion` | Omit for the default download card. `false` hides it. Never use it to dodge the product. |
| `faq` | 4 to 7 pairs. Rendered automatically, see section 5. Never repeat these in the body. |

---

## 3. Article structure

1. **H1**: the title, once. The page already renders it, so a leading `#` in the
   Markdown is stripped. Keep one for editing clarity if you like.
2. **Answer first.** The first paragraph answers the title question in plain
   words, ideally under 60 words. A reader who stops there should still be right.
3. **Short version.** A table or a 3 to 5 point summary on comparisons.
4. **Body sections.** H2 every 150 to 300 words, H3 only when a section has real
   subsections. Question shaped headings are good for answers engines.
5. **Practical part.** Steps, a week plan, a checklist, or whatever lets the
   reader act today.
6. **Sources.** Named links to the primary sources, not aggregators.
7. **Disclosure and date.** One italic line: when it was written, who makes the
   product, and that the app is not a medical device.

Length: 1,400 to 2,500 words for a guide or comparison. Shorter is fine for a
focused question. Never pad to hit a number.

---

## 4. Voice

Write like a person explaining something to a colleague.

- **No em dashes or en dashes.** Use a comma, a colon, a period or brackets.
  This is a hard rule.
- **US spelling:** license, behavior, color, organize, center.
- **Plain words.** Say "use" instead of "utilize", "help" instead of "facilitate".
- **Short sentences.** If a sentence needs a second comma to survive, split it.
- **Concrete details.** "A 19:00 reminder while you are cooking dinner" beats
  "untimely interruptions".
- **Admit limits.** Say what a feature does not do, and when another app is the
  better choice. Comparisons stay credible only if they are fair.
- **No medical promises.** "Can help you remember to pause", never "prevents eye
  damage". Point to a professional for persistent symptoms.

Banned phrasing (these read as generated text):

> in today's fast-paced world, delve, dive into, seamless, seamlessly, leverage, <!-- slop-ok -->
> robust, elevate, unlock the power, game changer, landscape, realm, tapestry, <!-- slop-ok -->
> testament to, it is not just X, it is Y, furthermore, moreover, that said as a <!-- slop-ok -->
> filler, "in conclusion" as a section. <!-- slop-ok -->

Also avoid: three item lists everywhere, every paragraph the same length, and
rhetorical questions stacked one after another.

---

## 5. FAQ

The FAQ lives in front matter. The post template renders it as a collapsible
section and emits matching `FAQPage` structured data, so the visible copy and
the schema can never disagree.

Rules:

- 4 to 7 questions. Use the phrases people search, phrased as questions.
- Answers of 40 to 60 words, complete without the rest of the article.
- No question that the article does not answer somewhere.
- No duplicate of a heading that already exists in the body.
- **Never write the FAQ into the Markdown body.** It will appear twice.

```yaml
faq:
  - question: "Do I need an account to use Blink Eye?"
    answer: "No. Blink Eye does not ask for an account, an email sign in or a cloud profile..."
```

The `FAQ` heading is added to the table of contents automatically.

---

## 6. Search and answer engines

On page checklist:

- [ ] Primary phrase in the title, the first 100 words, and one H2.
- [ ] `excerpt` under 155 characters and useful on its own.
- [ ] `keywords` list written, not a comma string.
- [ ] 2 or 3 internal links: `/en/download`, `/en/pricing`, `/en/features`, or a
      related post. Absolute URLs (`https://blinkeye.app/en/...`).
- [ ] 2 or more external sources for any factual or health claim.
- [ ] One comparison table if the post compares anything.
- [ ] Descriptive alt text on every image.
- [ ] All QA items answered without needing the article body.
- [ ] Date and product disclosure at the end.

Handled automatically by the template, so you do not write these by hand:
canonical URL, `x-default` and `en` hreflang, `BlogPosting`, `BreadcrumbList`
and `FAQPage` JSON-LD, `keywords` meta tag, sitemap entry, related-post links.

---

## 7. Images

| Use | Format | Size | Weight |
| --- | --- | --- | --- |
| Cover / OG | JPG | 1600px wide, 16:9 | under 300 KB |
| Inline illustration | WebP | 1400px wide | under 200 KB |

- Match the existing look: soft claymorphic 3D illustration, warm cream
  background, coral `#FE4C55`, lavender and mint accents, clean desk scenes.
- No text baked into the image. Text in generated art renders badly and cannot
  be translated or read by a screen reader.
- Alt text describes what is happening, not "image of Blink Eye".
- One inline image per 800 words is plenty.

---

## 8. Never do this

- Repeat the FAQ in the body.
- Write a second H1, or let the body repeat the page title.
- Claim a feature the app does not have, or describe a paid feature as free.
- Invent a competitor limitation. Link their documentation and stay current.
- Keyword stuff the intro or the alt text.
- Publish a comparison without a dated note, because app features change.
- Use em dashes or en dashes in article copy (the verification command above is the only place the character should appear).

---

## 9. Before you publish

```bash
cd website
npm run build          # must finish with no errors
```

Then check the built page:

```bash
grep -c "FAQPage" out/en/posts/<slug>.html
grep -o '<link rel="canonical"[^>]*>' out/en/posts/<slug>.html
grep -c "—" _posts/<slug>.md          # must print 0
```

Manual pass:

- [ ] Read the first paragraph aloud. Does it answer the title?
- [ ] Does every number, price and feature claim match the current app and site?
- [ ] Is each FAQ answer true on its own?
- [ ] Do the internal links resolve, and is the call to action the download page?
- [ ] Would you send this to a friend without apologizing for it?
