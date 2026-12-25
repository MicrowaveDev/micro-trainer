import { chromium } from "playwright";
import { preview } from "vite";
import assert from "node:assert/strict";
import { readFileSync, mkdirSync } from "node:fs";
mkdirSync(".local", { recursive: true });
const browser = await chromium.launch({
  executablePath: process.env.MT_BROWSER,
});
const server = await preview({ preview: { host: "127.0.0.1", port: 0 } });
try {
  const page = await browser.newPage({ viewport: { width: 440, height: 540 } });
  page.setDefaultTimeout(4000);
  const errors = [];
  page.on("pageerror", (e) => errors.push(String(e)));
  await page.addInitScript(
    (cards) => {
      let n = 0;
      window.__TAURI_INTERNALS__ = {
        invoke: async (cmd, args) => {
          if (cmd === "init")
            return {
              cards,
              root: "/temporary/Micro Trainer/Interviews",
              speech: true,
            };
          if (cmd === "recover") return [];
          if (cmd === "start") {
            window.options = args.options;
            const sessionId = String(++n);
            window.frame = {
              status: "Recording",
              sessionId,
              sequence: 1,
              elapsedMs: 1000,
              levels: [0.6, 0.1],
              turns: [],
              path: "/temporary/Interviews/example",
            };
            window.add = (i) => {
              window.frame.turns.push({
                turnId: String(i),
                revision: 1,
                text: "Question " + i,
                result: "Library",
                cards: cards.slice(0, 2),
              });
              window.frame.sequence++;
            };
            window.add(1);
            return sessionId;
          }
          if (cmd === "snapshot") return structuredClone(window.frame);
          if (cmd === "control" && args.action === "stop") {
            window.frame.sequence++;
            window.frame.status = n === 1 ? "Saved" : "Partial";
            if (n === 2) window.frame.error = "Disk full";
          }
        },
      };
    },
    JSON.parse(readFileSync("contracts/cards.json")),
  );
  await page.goto(server.resolvedUrls.local[0]);
  const toggle = page.getByTestId("toggle"),
    button = (name) => page.getByRole("button", { name, exact: true });
  const shot = (name) => page.screenshot({ path: ".local/" + name + ".png" });
  await page.getByText("Sample library · 52 cards").waitFor();
  await shot("setup");
  await button("Settings").click();
  const gpt = page.getByLabel("Ask GPT when the library finds no match");
  assert.equal(await gpt.isChecked(), false);
  await gpt.check();
  await button("Done").click();
  assert.equal(await toggle.isDisabled(), true);
  await button("Settings").click();
  await page.getByLabel("OpenAI API key").fill("mock-only");
  await button("Done").click();
  await page.getByText("GPT enabled.").waitFor();
  const language = page.getByLabel("Interview language");
  assert.equal(await language.inputValue(), "auto");
  await language.selectOption("ru");
  await toggle.click();
  await page.getByText("Question 1", { exact: true }).waitFor();
  assert.equal(await page.evaluate(() => window.options.language), "ru");
  assert.equal(await page.evaluate(() => window.options.gpt), true);
  await button("Next answer").click();
  await page.evaluate(() => {
    window.add(2);
    window.add(3);
  });
  await button("New question").waitFor();
  await page
    .getByText(/Retry transient/)
    .first()
    .waitFor();
  await shot("live");
  await button("New question").click();
  await page.getByText("Question 3", { exact: true }).waitFor();
  await page.keyboard.press("Alt+ArrowUp");
  await page.getByText("Question 2", { exact: true }).waitFor();
  await page.keyboard.press("Alt+ArrowUp");
  await page
    .getByText(/Retry transient/)
    .first()
    .waitFor();
  await page.keyboard.press("Control+2");
  const search = page.getByRole("searchbox");
  await search.fill("evaluate");
  const library = page.getByTestId("library");
  await library.locator("summary").first().click();
  await library.evaluate((el) => (el.scrollTop = 180));
  await page.evaluate(() => window.add(4));
  await button("Live ●").waitFor();
  await shot("library");
  await button("Live ●").click();
  await button("All Q&A").click();
  assert.equal(await search.inputValue(), "evaluate");
  assert.equal(await library.locator("details[open]").count(), 1);
  assert.equal(await library.evaluate((el) => el.scrollTop), 180);
  await toggle.click();
  await page.getByRole("link").waitFor();
  await shot("saved");
  await button("New session").click();
  await toggle.click();
  await page.getByText("Question 1", { exact: true }).waitFor();
  assert.equal(await page.evaluate(() => window.options.key), "");
  await page.evaluate(() => {
    Object.assign(window.frame.turns[0], {
      result: "Waiting for GPT…",
      cards: [],
      language: "ru",
    });
    window.frame.sequence++;
  });
  await page.getByText("Waiting for GPT…").waitFor();
  await page.evaluate(() => {
    Object.assign(window.frame.turns[0], {
      result: "GPT",
      suggestion: "Столица Перу — Лима.",
    });
    window.frame.sequence++;
  });
  await page.getByText("GPT · RU").waitFor();
  await page.getByText("Столица Перу — Лима.").waitFor();
  await page.evaluate(() => {
    window.frame = {
      ...window.frame,
      sequence: 999,
      sessionId: "1",
      status: "Saved",
    };
  });
  await page.waitForTimeout(200);
  assert.equal(await toggle.textContent(), "Stop");
  await page.evaluate(() => {
    window.frame.sessionId = "2";
    window.frame.status = "Recording";
  });
  await toggle.click();
  await page.getByText(/Disk full/).waitFor();
  assert.deepEqual(errors, []);
  console.log(
    "Mock IPC UI passed: pin, history, library, stale event, saved, disk failure",
  );
} finally {
  await browser.close();
  await server.close();
}
