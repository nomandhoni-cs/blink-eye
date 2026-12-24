const ContribRocks = async () => {
  const data = await fetch(
    "https://contrib.rocks/image?repo=nomandhoni-cs/blink-eye"
  );
  const svgContent = await data.text();
  return <span className="block [&>svg]:h-auto [&>svg]:w-full" dangerouslySetInnerHTML={{ __html: svgContent }} />;
};

export default ContribRocks;
