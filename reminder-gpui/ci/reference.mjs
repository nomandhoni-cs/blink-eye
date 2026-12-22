// Screenshots the React reminder backgrounds in headless Chromium (software
// WebGL), as the reference for the native ports.
import { spawn } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { chromium } from "playwright";

const server = spawn("npx", ["vite", "--port", "1420"], { stdio: "inherit" });
const base = "http://localhost:1420";
for (let i = 0; ; i++) {
  try {
    await fetch(base);
    break;
  } catch (error) {
    if (i > 60) throw error;
    await new Promise((resolve) => setTimeout(resolve, 1000));
  }
}

mkdirSync("screenshots", { recursive: true });
const browser = await chromium.launch({
  args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--ignore-gpu-blocklist"],
});
// Shrinks a frame in the browser until its base64 fits in a check run, so the
// job needs no image tools from the system.
const shrinker = await browser.newPage();
const shrink = (png) =>
  shrinker.evaluate(async (data) => {
    const image = new Image();
    image.src = `data:image/png;base64,${data}`;
    await image.decode();
    const canvas = document.createElement("canvas");
    for (const [width, quality] of [[960, 0.82], [960, 0.65], [960, 0.45], [960, 0.3], [640, 0.55], [480, 0.5]]) {
      canvas.width = width;
      canvas.height = (width * 9) / 16;
      canvas.getContext("2d").drawImage(image, 0, 0, canvas.width, canvas.height);
      const jpeg = canvas.toDataURL("image/jpeg", quality).split(",")[1];
      if (jpeg.length < 65000 || width === 480) return jpeg;
    }
  }, png.toString("base64"));

const config = encodeURIComponent(JSON.stringify({ isPremium: true }));
for (const style of readFileSync("reminder-gpui/ci/styles.txt", "utf8").split("\n").filter(Boolean)) {
  const page = await browser.newPage({ viewport: { width: 1280, height: 720 }, colorScheme: "dark" });
  await page.goto(`${base}/reminder-${style}.html?minimal=true&config=${config}`);
  await page.waitForTimeout(5000);
  for (const [x, y] of [[380, 250], [420, 270], [470, 300]]) await page.mouse.move(x, y);
  await page.waitForTimeout(1000);
  const jpeg = await shrink(await page.screenshot());
  writeFileSync(`screenshots/${style}.jpg`, Buffer.from(jpeg, "base64"));
  await page.close();
}
await browser.close();
server.kill();
process.exit(0);
