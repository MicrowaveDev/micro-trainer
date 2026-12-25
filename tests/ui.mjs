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
      window.commands = [];
      window.__TAURI_INTERNALS__ = {
        invoke: async (cmd, args) => {
          window.commands.push(cmd === "control" ? args.action : cmd);
          if (cmd === "init")
            return {
              cards,
              root: "/temporary/Micro Trainer/Interviews",
              speech: true,
              demo: location.hash === "#demo",
            };
          if (cmd === "load") return cards;
          if (cmd === "recover") {
            window.recoveryRoot = args.root;
            return [];
          }
          if (cmd === "start") {
            if (window.rejectStart) throw new Error("Mock start rejected");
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
    JSON.parse(readFileSync("contracts/cards.json")).map((c, i) =>
      i === 0
        ? {
            ...c,
            tags: [
              ...c.tags,
              "company:micro1",
              "role:frontend_engineer",
              "topic:" + "architecture".repeat(12),
            ],
          }
        : c,
    ),
  );
  await page.goto(server.resolvedUrls.local[0]);
  const toggle = page.getByTestId("toggle"),
    button = (name) => page.getByRole("button", { name, exact: true });
  const shot = async (name) => {
    await page.evaluate(() =>
      Promise.all(
        document.getAnimations().map((a) => a.finished.catch(() => {})),
      ),
    );
    await page.screenshot({ path: ".local/" + name + ".png" });
  };
  await page.getByText("Sample library · 52 cards").waitFor();
  await page.evaluate(() => document.fonts.ready);
  const checkContrast = async () => {
    const ratios = await page.evaluate(() => {
      const style = getComputedStyle(document.documentElement);
      function luminance(key) {
        const rgb = style
          .getPropertyValue("--" + key)
          .trim()
          .slice(1)
          .replace(/^(.)(.)(.)$/, "$1$1$2$2$3$3")
          .match(/../g)
          .map((v) => parseInt(v, 16) / 255)
          .map((v) =>
            v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4,
          );
        return 0.2126 * rgb[0] + 0.7152 * rgb[1] + 0.0722 * rgb[2];
      }
      return [
        ["primary-ink", "cta"],
        ["ink", "paper"],
        ["body", "card"],
        ["muted", "soft"],
        ["accent", "soft"],
        ["red", "paper"],
      ].map((pair) => {
        const [a, b] = pair.map(luminance);
        return (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
      });
    });
    console.log(
      "Minimum tested palette contrast",
      Math.min(...ratios).toFixed(2),
    );
    assert(Math.min(...ratios) >= 4.5);
  };
  await checkContrast();
  await shot("setup");
  assert(
    await page
      .locator(".bar .tag span")
      .evaluate((el) => el.scrollWidth <= el.clientWidth),
  );
  await page.emulateMedia({ colorScheme: "dark" });
  await page.locator("html[data-theme=dark]").waitFor();
  await checkContrast();
  await shot("setup-dark");
  await page.emulateMedia({ colorScheme: "light" });
  await page.locator("html[data-theme=light]").waitFor();
  assert.equal(await toggle.textContent(), "Start session");
  assert(await toggle.isDisabled());
  assert(!(await page.getByLabel(/Everyone agrees/).isChecked()));
  assert.deepEqual(await page.evaluate(() => window.commands), [
    "init",
    "recover",
  ]);
  await page
    .getByText(/No speech model/)
    .first()
    .waitFor();
  await button("Audio input").click();
  await page.waitForTimeout(200);
  await shot("mode");
  await page.keyboard.press("Escape");
  const choose = async (label, value) => {
    await button(label).click();
    await page.getByRole("dialog").getByRole("button", { name: value }).click();
  };
  const fits = async () =>
    assert.deepEqual(
      await page.evaluate(() =>
        [
          document.documentElement,
          ...document.querySelectorAll(
            "main,.bar,nav,.globe span,.panel,.library,.reading,.settings,dialog[open]",
          ),
        ]
          .filter((el) => el.scrollWidth > el.clientWidth + 1)
          .map((el) => [el.className, el.scrollWidth, el.clientWidth]),
      ),
      [],
    );
  await choose("Audio input", /Demo/);
  await shot("demo");
  await button("All Q&A").click();
  await shot("browse");
  await button("Interview language").click();
  await page.waitForTimeout(200);
  await shot("language");
  await page.keyboard.press("Escape");
  await button("Company, role or topic").click();
  await page.waitForTimeout(200);
  await shot("topics");
  await page.getByLabel("Find topic").fill("architecture");
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Enter");
  await page.setViewportSize({ width: 360, height: 460 });
  await fits();
  await shot("narrow");
  await choose("Company, role or topic", /All topics/);
  await choose("Audio input", /Live session/);
  assert.equal(await toggle.textContent(), "Start session");
  assert(await toggle.isDisabled());
  await fits();
  await shot("permissions");
  await button("Live").click();
  await shot("setup-small");
  await fits();
  assert(
    await page
      .locator(".bar .tag span")
      .evaluate((el) => el.scrollWidth <= el.clientWidth),
  );

  await button("All Q&A").click();
  await button("Review permissions").click();
  const consent = page.getByLabel(/Everyone agrees/);
  await consent.check();
  assert(await toggle.isEnabled());
  await shot("ready");
  await choose("Audio input", /WAV replay/);
  assert(await toggle.isDisabled());
  assert.equal(await toggle.textContent(), "Play replay");
  await choose("Audio input", /Live session/);
  assert(!(await consent.isChecked()));
  await button("Settings").click();
  await shot("settings");
  await choose("Theme", "Dark");
  await button("Increase font").click();
  await choose("Knowledge", "Record only");
  await button("Done").click();
  assert.equal(await toggle.textContent(), "Record");
  await shot("dark");
  await fits();
  await button("Settings").click();
  await choose("Knowledge", "Memora · search");
  await page.locator("[name=origin]").fill("https://mock.invalid");
  await page.locator("[name=password]").fill("mock-password");
  await page.locator("[name=token]").fill("mock-token");
  await button("Load library").click();
  await button("Done").click();
  await consent.check();
  assert(await toggle.isDisabled());
  await page.getByLabel(/Send Call questions/).check();
  assert(await toggle.isEnabled());
  await choose("Audio input", /Demo/);
  assert(await toggle.isDisabled());
  await page.evaluate(() => (location.hash = "demo"));
  await page.reload();
  await page.getByText("Sample library · 52 cards").waitFor();
  assert.equal(await toggle.textContent(), "Start demo");
  assert(await toggle.isEnabled());
  assert.deepEqual(await page.evaluate(() => window.commands), [
    "init",
    "recover",
  ]);
  await page.setViewportSize({ width: 440, height: 540 });
  await button("Settings").click();
  await choose("Theme", "Light");
  const gpt = page.getByLabel("Ask GPT when the library finds no match");
  assert.equal(await gpt.isChecked(), false);
  await gpt.check();
  await button("Done").click();
  assert.equal(await toggle.isDisabled(), true);
  await button("Settings").click();
  await page.getByLabel("OpenAI API key").fill("mock-only");
  await button("Done").click();
  await page.getByText("GPT enabled.").waitFor();
  const language = button("Interview language");
  assert.equal(await language.textContent(), "Auto language");
  await choose("Interview language", "Русский");
  assert.deepEqual(await page.evaluate(() => ({ ...localStorage })), {
    theme: "light",
    font: "18",
    topic: "",
    language: "ru",
  });
  await toggle.click();
  await page.getByText("Question 1", { exact: true }).waitFor();
  assert.equal(await page.evaluate(() => window.options.language), "ru");
  assert.equal(await page.evaluate(() => window.options.gpt), true);
  await button("Settings").click();
  assert.equal(await button("Input").count(), 0);
  assert(await toggle.isVisible());
  await button("Done").click();
  await page.evaluate(() => {
    window.frame.elapsedMs = 3661000;
    window.frame.sequence++;
  });
  await page.getByText(/1:01:01/).waitFor();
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
  await page.keyboard.press("Control+f");
  await search.fill("no-results");
  await page.getByText("No matching questions").waitFor();
  await button("Clear search").click();
  await search.fill("evaluate");
  const library = page.getByTestId("library");
  await library.locator("summary").first().click();
  await page.waitForTimeout(200);
  await shot("expanded");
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
    window.frame.turns[0].cards.length = 1;
    window.frame.turns[0].translated = true;
    window.frame.sequence++;
  });
  await page.getByText("Translated", { exact: true }).waitFor();
  assert.equal(await button("Next answer").count(), 0);
  await button("Settings").click();
  await choose("Theme", "Dark");
  await button("Done").click();
  await page.setViewportSize({ width: 360, height: 460 });
  await fits();
  await page.waitForTimeout(200);
  await shot("live-dark");
  await page.getByLabel("Question", { exact: true }).fill("Manual test");
  await page.keyboard.press("Control+Enter");
  assert(await page.evaluate(() => window.commands.includes("ask")));
  await page.evaluate(() => {
    window.frame.turns[0].cards[0].answer = "long".repeat(900);
    window.frame.sequence++;
  });
  await page
    .locator(".reading article")
    .getByText(/longlong/)
    .waitFor();
  await fits();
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
  // Simulate an interrupted capture with mock IPC only.
  await page.evaluate(() => (location.hash = ""));
  await page.reload();
  await page.getByText("Sample library · 52 cards").waitFor();
  const archive = "/temporary/Custom archive";
  await button("Settings").click();
  await page.getByLabel("Interview folder").fill(archive);
  await gpt.check();
  await page.getByLabel("OpenAI API key").fill("mock-recovery-key");
  await button("Done").click();
  await consent.check();
  await page.evaluate(() => (window.rejectStart = true));
  await toggle.click();
  await page
    .getByRole("alert")
    .getByText(/Mock start rejected/)
    .waitFor();
  assert.equal(
    await page.evaluate(() => localStorage.interviews),
    "/temporary/Micro Trainer/Interviews",
  );
  await page.evaluate(() => (window.rejectStart = false));
  await toggle.click();
  await page.getByText("Question 1", { exact: true }).waitFor();
  assert.deepEqual(await page.evaluate(() => ({ ...localStorage })), {
    theme: "dark",
    font: "18",
    topic: "",
    language: "ru",
    interviews: archive,
  });
  await page.reload();
  await page.getByText(archive, { exact: true }).waitFor();
  assert.equal(await page.evaluate(() => window.recoveryRoot), archive);
  assert.deepEqual(await page.evaluate(() => window.commands), [
    "init",
    "recover",
  ]);
  assert(!(await consent.isChecked()));
  assert(await toggle.isDisabled());
  await button("Settings").click();
  assert(!(await gpt.isChecked()));
  assert.equal(await page.getByLabel("OpenAI API key").count(), 0);
  assert.deepEqual(errors, []);
  console.log(
    "Mock IPC UI passed: pin, history, library, stale event, saved, disk failure, recovery after reload",
  );
} finally {
  await browser.close();
  await server.close();
}
