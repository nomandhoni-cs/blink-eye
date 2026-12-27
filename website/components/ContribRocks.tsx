const ContribRocks = () => {
  // Render the contrib.rocks image directly instead of fetching its SVG
  // markup and injecting it with dangerouslySetInnerHTML — third-party
  // markup should never be spliced into the page (React Doctor:
  // dangerous-html-sink). The image URL serves the same graphic.
  return (
    <span className="block">
      {/* eslint-disable-next-line @next/next/no-img-element -- contrib.rocks serves an SVG image; an <img> cannot execute its contents */}
      <img
        src="https://contrib.rocks/image?repo=nomandhoni-cs/blink-eye"
        alt="Blink Eye contributors"
        className="h-auto w-full"
      />
    </span>
  );
};

export default ContribRocks;
