import { chromium } from "playwright";
import { preview } from "vite";
import assert from "node:assert/strict";
import { mkdirSync, readFileSync } from "node:fs";

mkdirSync(".local", { recursive: true });
const browser = await chromium.launch({
  executablePath: process.env.MT_BROWSER,
});
const server = await preview({ preview: { host: "127.0.0.1", port: 0 } });
try {
  for (const width of [360, 440])
    for (const theme of ["light", "dark"]) {
      const page = await browser.newPage({
        viewport: { width, height: width === 360 ? 460 : 540 },
        deviceScaleFactor: width === 360 ? 1.5 : 1,
      });
      page.setDefaultTimeout(4500);
      const errors = [];
      page.on("pageerror", (e) => errors.push(String(e)));
      await page.addInitScript((theme) => {
        localStorage.theme = theme;
        localStorage.termsVersion = "1";
        window.opens = [];
        let n = 0;
        window.__TAURI_INTERNALS__ = {
          transformCallback: () => 1,
          invoke: async (cmd, args) => {
            if (cmd === "init")
              return {
                demo: true,
                root: "/synthetic",
                cards: [],
                speech: false,
              };
            if (cmd === "recover") return [];
            if (cmd === "load")
              return { id: "cards", cards: JSON.parse(args.import) };
            if (cmd === "start") {
              window.options = args.options;
              window.frame = {
                sessionId: String(++n),
                status: args.options.mode === "typed" ? "Typing" : "Recording",
                sequence: 1,
                elapsedMs: 1200,
                levels: [0, 0],
                turns: [],
              };
              return window.frame.sessionId;
            }
            if (cmd === "snapshot") return structuredClone(window.frame);
            if (cmd === "control" && args.action === "stop") {
              const typed = window.frame.status === "Typing";
              Object.assign(window.frame, {
                status: typed ? "Idle" : "Saved",
                path: typed ? "" : "/synthetic/session",
                sequence: 2,
                review: window.options.review ? window.result : undefined,
              });
            }
            if (cmd === "open_review") {
              window.opens.push(args);
              if (window.blocked) throw Error("/secret");
            }
          },
        };
      }, theme);
      const button = (name) => page.getByRole("button", { name, exact: true });
      const audio = async () => {
        await button("Settings").click();
        const section = page.getByTestId("section-audio");
        if ((await section.getAttribute("aria-expanded")) !== "true")
          await section.click();
      };
      const toggle = page.getByRole("switch", { name: "Save session reviews" });
      const open = button("Open review folder");
      const shot = async (label) => {
        assert(
          await page.evaluate(() => document.body.scrollWidth <= innerWidth),
        );
        await page.screenshot({
          path: `.local/review-${width}-${theme}-${label}.png`,
        });
      };
      await page.goto(server.resolvedUrls.local[0]);
      await audio();
      assert.equal(await toggle.getAttribute("aria-checked"), "false");
      await toggle.press("Space");
      await open.focus();
      await shot("settings");
      await button("Session review details").click();
      await page.getByText(/source hashes/).waitFor();
      await shot("help");
      await page.keyboard.press("Escape");
      await page.getByText(/source hashes/).waitFor({ state: "hidden" });
      await toggle.waitFor();
      await page.reload();
      await audio();
      assert.equal(await toggle.getAttribute("aria-checked"), "true");
      await open.click();
      await button("Audio input").click();
      await button("Type questions").click();
      await page.getByTestId("section-library").click();
      await button("Library source").click();
      await button("Local JSON").click();
      await page.locator('input[type="file"]').setInputFiles({
        name: "test.json",
        mimeType: "application/json",
        buffer: readFileSync("contracts/cards.json"),
      });
      await button("Replace").waitFor();
      await button("Done").click();
      const run = async (result, start = "Start typing") => {
        await page.evaluate((v) => (window.result = v), result);
        await button(start).click();
        if (start === "Start typing") {
          await page.getByText("Text only · Review on").waitFor();
        }
        await button("Stop").click();
        await button("Back to home").waitFor();
        assert.equal(await page.evaluate(() => window.options.review), true);
      };
      await run({ status: "saved", count: 2 });
      await page.getByText("Typing session ended").waitFor();
      await page.getByText(/Delete this session/).waitFor();
      await shot("saved");
      await page.evaluate(() => (window.blocked = true));
      await open.click();
      await page
        .getByRole("alert")
        .filter({ hasText: "Couldn’t open" })
        .waitFor();
      await page.evaluate(() => (window.blocked = false));
      await open.click();
      assert.deepEqual(await page.evaluate(() => window.opens), [
        { current: false },
        { current: true },
        { current: true },
      ]);
      await button("Back to home").click();
      await run({ status: "empty" });
      await page.getByText("Nothing to review.").waitFor();
      await button("Back to home").click();
      await audio();
      await button("Audio input").click();
      await button("Listen to the call").click();
      await button("Done").click();
      await run({ status: "failed" }, "Start without transcription");
      await page.getByText("Recording saved").waitFor();
      await page
        .getByRole("alert")
        .filter({ hasText: "Review wasn’t saved" })
        .waitFor();
      await shot("failed");
      await button("Back to home").click();
      await audio();
      await toggle.click();
      await open.click();
      await page.reload();
      await audio();
      assert.equal(await toggle.getAttribute("aria-checked"), "false");
      assert.deepEqual(errors, []);
      await page.close();
      console.log(width, theme, "review passed");
    }
} finally {
  await browser.close();
  await server.close();
}
