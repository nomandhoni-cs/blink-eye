// Screenshots the React reminder backgrounds in headless Chromium (software
// WebGL), as the reference for the native ports.
import { spawn } from "node:child_process";
import { mkdirSync, readFileSync } from "node:fs";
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
const config = encodeURIComponent(JSON.stringify({ isPremium: true }));
for (const style of readFileSync("reminder-gpui/ci/styles.txt", "utf8").split("\n").filter(Boolean)) {
  const page = await browser.newPage({ viewport: { width: 1280, height: 720 }, colorScheme: "dark" });
  await page.goto(`${base}/reminder-${style}.html?minimal=true&config=${config}`);
  await page.waitForTimeout(5000);
  for (const [x, y] of [[380, 250], [420, 270], [470, 300]]) await page.mouse.move(x, y);
  await page.waitForTimeout(1000);
  await page.screenshot({ path: `screenshots/${style}.png` });
  await page.close();
}
await browser.close();
server.kill();
process.exit(0);
