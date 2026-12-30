import { chromium } from "playwright";
import { preview } from "vite";
import assert from "node:assert/strict";
import { mkdirSync } from "node:fs";

mkdirSync(".local", { recursive: true });
const browser = await chromium.launch({
  executablePath: process.env.MT_BROWSER,
});
const server = await preview({ preview: { host: "127.0.0.1", port: 0 } });
const url = server.resolvedUrls.local[0];
try {
  for (const [width, height] of [
    [360, 460],
    [440, 540],
  ])
    for (const colorScheme of ["light", "dark"]) {
      const page = await browser.newPage({
        viewport: { width, height },
        colorScheme,
        deviceScaleFactor: width === 360 ? 1.5 : 1,
      });
      page.setDefaultTimeout(4500);
      const errors = [];
      page.on("pageerror", (e) => errors.push(String(e)));
      await page.route("**/*", (route) => {
        if (!route.request().url().startsWith(url)) {
          errors.push("External request");
          return route.abort();
        }
        return route.continue();
      });
      const a = "2026-03-03-practice",
        b = "2026-03-02-another",
        bad = "2026-03-01-broken";
      await page.addInitScript(
        ({ a, b, bad }) => {
          const folder = (window.folder = JSON.parse(
            sessionStorage.saved ?? "null",
          ) ?? {
            label: "Preparations",
            keys: [a, b, bad],
            saved: false,
            stale: false,
          });
          window.starts = [];
          let revision = 0;
          const read = () => {
            if (folder.selected) {
              const company = folder.selected === a ? "example" : "second";
              folder.cards = Array.from(
                { length: window.single ? 1 : 2 },
                (_, i) => ({
                  question: "Question " + company + " " + i,
                  answer: "Answer " + i,
                  documentKey: folder.selected,
                  blockKey: "q0" + (i + 1),
                  tags: [
                    "company:" + company,
                    "role:test",
                    "interview:" + folder.selected,
                    "topic:cache",
                  ],
                }),
              );
            }
            folder.stale = !!window.invalid;
            folder.error = folder.stale
              ? "Unsupported interview format. Check questions."
              : null;
            folder.revision = String(++revision);
            return structuredClone(folder);
          };
          window.__TAURI_INTERNALS__ = {
            invoke: async (cmd, args) => {
              switch (cmd) {
                case "init":
                  if (sessionStorage.holdRestore)
                    await new Promise(
                      (resolve) => (window.releaseRestore = resolve),
                    );
                  return {
                    cards: [],
                    root: "/mock/archive",
                    speech: true,
                    earlyAvailable: true,
                    folder: folder.saved ? read() : null,
                  };
                case "recover":
                  if (args.root !== "/mock/archive")
                    throw Error("Wrong archive");
                  return [];
                case "speech_files":
                  return { model: "/mock/model", silero: "/mock/vad" };
                case "suggestion_files":
                  return "/mock/pack";
                case "interview_folder": {
                  const r = args.request;
                  if (
                    (r.action === "open" && !folder.connected) ||
                    r.action === "leave"
                  )
                    return null;
                  if (r.action === "choose") {
                    if (!window.confirmFolder) return { cancelled: true };
                    folder.connected = true;
                  }
                  if (r.action === "select") {
                    if (r.key === bad) throw "Unsupported interview format.";
                    folder.selected = r.key;
                  }
                  if (r.action === "disconnect") {
                    delete sessionStorage.saved;
                    folder.connected = false;
                    return null;
                  }
                  if (r.action === "remember") folder.saved = r.enabled;
                  if (folder.saved)
                    sessionStorage.saved = JSON.stringify({
                      saved: true,
                      selected: folder.selected,
                      keys: folder.keys,
                      label: folder.label,
                      connected: true,
                    });
                  else delete sessionStorage.saved;
                  if (window.delay && r.action === "refresh")
                    await new Promise((resolve) => (window.release = resolve));
                  return read();
                }
                case "start": {
                  window.starts.push(args.options);
                  window.frame = {
                    status: "Recording",
                    sessionId: "mock",
                    sequence: 1,
                    elapsedMs: 1000,
                    levels: [0.5, 0.2],
                    turns: [
                      {
                        turnId: "1",
                        revision: 1,
                        text: "Question",
                        result: "Library",
                        cards:
                          args.options.provider === "folder"
                            ? folder.cards
                            : [],
                      },
                    ],
                  };
                  return "mock";
                }
                case "snapshot":
                  return structuredClone(window.frame);
                case "control":
                  if (args.action === "stop") {
                    window.frame.status = "Idle";
                    window.frame.turns = [];
                    window.frame.sequence++;
                  }
                  return;
                case "load":
                  return [
                    {
                      question: "Other",
                      answer: "Other",
                      tags: ["company:example"],
                      documentKey: "other",
                      blockKey: "1",
                    },
                  ];
                default:
                  throw Error("Unexpected IPC " + cmd);
              }
            },
          };
        },
        { a, b, bad },
      );
      const button = (name) => page.getByRole("button", { name, exact: true });
      const shot = async (name) => {
        await page.mouse.move(1, 1);
        await page.evaluate(() => document.fonts.ready);
        await page.screenshot({
          path:
            ".local/interview-" +
            width +
            "-" +
            colorScheme +
            "-" +
            name +
            ".png",
        });
        assert(
          await page.evaluate(
            () => document.documentElement.scrollWidth <= innerWidth,
          ),
        );
      };
      const pick = async (label, value) => {
        await button(label).click();
        await page
          .getByRole("dialog")
          .getByRole("button", { name: value })
          .click();
      };
      const done = () => button("Done").click();
      const source = () => page.getByTestId("source-summary").click();
      const toggle = page.getByTestId("toggle");
      await page.goto(url);
      await source();
      await pick("Library source", "Interview folder");
      await shot("first");
      const connect = button("Choose interview folder");
      await connect.click();
      await connect.waitFor();
      await page.evaluate(() => (window.confirmFolder = true));
      await connect.click();
      await button("Interview").focus();
      await page.keyboard.press("Enter");
      await page.keyboard.press("Escape");
      await button("Interview").click();
      await page.getByRole("dialog").getByRole("button", { name: a }).focus();
      await page.keyboard.press("Enter");
      await page.getByText(/2 cards/).waitFor();
      await shot("selected");
      await page.getByRole("switch", { name: "Reopen on launch" }).click();
      await done();
      const tag = button("Company, role or topic");
      assert.match(await tag.innerText(), /Example/);
      await pick("Company, role or topic", "Cache");
      assert.equal(await page.evaluate(() => localStorage.topic), undefined);
      await source();
      await button("Reload").click();
      await done();
      assert.match(await tag.innerText(), /Cache/);
      await page.evaluate(() => (sessionStorage.holdRestore = "yes"));
      await page.reload();
      await page.waitForFunction(() => window.releaseRestore !== undefined);
      assert(await button("Settings").isDisabled());
      assert.equal(await page.evaluate(() => window.starts.length), 0);
      await page.evaluate(() => {
        delete sessionStorage.holdRestore;
        window.releaseRestore();
      });
      await page.getByText(a, { exact: true }).waitFor();
      assert.match(await tag.innerText(), /Example/);
      assert(await toggle.isDisabled());
      await page.getByLabel("Accept Terms of Use").click();
      await page.getByText(/during English speech/).waitFor();
      await shot("restart");
      await source();
      await pick("Interview", bad);
      await page.getByText("Unsupported interview format.").waitFor();
      assert.equal(await button("Interview").innerText(), a);
      await pick("Interview", b);
      await done();
      assert.match(await tag.innerText(), /Second/);
      await button("All Q&A").click();
      await page.getByText("Question second 0").waitFor();
      await shot("library");
      await button("Live").click();
      await page.evaluate(() => (window.single = true));
      await toggle.click();
      await page.getByText(/Interview updated/).waitFor();
      assert.equal(await page.evaluate(() => window.starts.length), 0);
      await done();
      await page.getByText("Answers appear after speech.").waitFor();
      await page.evaluate(() => (window.invalid = true));
      await toggle.click();
      await page.getByLabel("Use previous cards once").waitFor();
      await shot("failure");
      await done();
      assert(await toggle.isDisabled());
      await source();
      await page.getByLabel("Use previous cards once").check();
      await done();
      await toggle.click();
      await button("Stop").waitFor();
      assert(
        await page.evaluate(
          () => window.starts[0].stale && !window.starts[0].earlyPack,
        ),
      );
      await toggle.click();
      await button("Start session").waitFor();
      assert(await toggle.isDisabled());
      await source();
      await page.evaluate(() => {
        window.invalid = false;
        window.single = false;
      });
      await button("Reload").click();
      await done();
      await page.evaluate(() => (window.delay = true));
      await toggle.click();
      await page.waitForFunction(() => window.release !== undefined);
      assert(await toggle.isDisabled());
      await page.evaluate(() => window.release());
      await page.getByRole("article").filter({ hasText: "Answer 0" }).waitFor();
      const start = await page.evaluate(() => window.starts[1]);
      assert(
        start.provider === "folder" &&
          start.tag === "company:second" &&
          start.earlyPack === "/mock/pack" &&
          !start.key &&
          !start.allow &&
          !start.gpt &&
          !start.translator &&
          !start.assistance,
      );
      await shot("recording");
      await toggle.click();
      await button("Start session").waitFor();
      await source();
      await pick("Library source", "Memora · search");
      await page.locator("[name=origin]").fill("https://mock.invalid");
      await page.locator("[name=password]").fill("mock");
      await page.locator("[name=token]").fill("mock");
      await button("Load library").click();
      await done();
      assert.match(await tag.innerText(), /All topics/);
      await toggle.click();
      await button("Stop").waitFor();
      const outbound = await page.evaluate(() => window.starts.at(-1));
      assert(
        outbound.provider === "connected" &&
          outbound.tag === "" &&
          !outbound.revision &&
          !outbound.stale,
      );
      await toggle.click();
      await button("Start session").waitFor();
      await source();
      await pick("Library source", "Interview folder");
      await button("Disconnect").click();
      await connect.waitFor();
      await done();
      assert(await toggle.isDisabled());
      await page.reload();
      await page.getByText("Sample library", { exact: true }).waitFor();
      assert.deepEqual(errors, []);
      await page.close();
      console.log("Interview mock IPC passed", width, height, colorScheme);
    }
} finally {
  await browser.close();
  await server.close();
}
