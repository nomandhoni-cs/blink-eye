import { type Author } from "./author";

export type Post = {
  slug: string;
  title: string;
  date: string;
  dateModified?: string;
  keywords: string | string[];
  coverImage: string;
  author: Author;
  excerpt: string;
  ogImage: {
    url: string;
  };
  /**
   * Optional question and answer pairs that appear at the end of the article.
   * They are rendered as visible headings and emitted as FAQPage structured
   * data so search and answer engines can quote them directly.
   */
  faq?: {
    question: string;
    answer: string;
  }[];
  content: string;
  preview?: boolean;
  promotion?: false | {
    title?: string;
    description?: string;
    buttonText?: string;
    buttonHref?: string;
  };
};
