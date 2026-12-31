import { chromium } from "playwright";
import { preview } from "vite";
import assert from "node:assert/strict";
import { mkdirSync } from "node:fs";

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
      });
      page.setDefaultTimeout(4000);
      await page.addInitScript((theme) => {
        localStorage.termsVersion = "1";
        localStorage.theme = theme;
        let n = 0;
        window.calls = [];
        window.__TAURI_INTERNALS__ = {
          transformCallback: () => 1,
          invoke: async (cmd, args) => {
            if (cmd === "init")
              return {
                demo: true,
                root: "/temporary/Interviews",
                cards: [],
                speech: true,
              };
            if (cmd === "recover") return [];
            if (cmd === "start") {
              window.frame = {
                status: "Recording",
                sessionId: String(++n),
                sequence: 1,
                elapsedMs: 71000,
                turns: [],
                levels: [0, 0],
                path: "/temporary/Interviews/session",
              };
              return window.frame.sessionId;
            }
            if (cmd === "snapshot") return structuredClone(window.frame);
            if (cmd === "control") {
              window.calls.push([args.session, args.action]);
              if (args.action === "stop") {
                Object.assign(window.frame, window.outcome);
                window.frame.sequence++;
              }
              if (args.action === "cancelRepair") {
                window.frame.repair = "cancelled";
                window.frame.sequence++;
              }
            }
          },
        };
      }, theme);
      await page.goto(server.resolvedUrls.local[0]);
      const button = (name) => page.getByRole("button", { name, exact: true });
      const shot = (name) =>
        page.screenshot({
          path:
            ".local/completion-" + width + "-" + theme + "-" + name + ".png",
        });
      const recognition = { status: "Partial", cause: "queueFull" };
      for (const [i, outcome] of [
        { status: "Saved" },
        { status: "Saved", recognition },
        { status: "Saved", recognition, repair: "Running" },
        { status: "Saved", recognition, repair: "Running" },
        { status: "Partial", recognition, error: "Capture queue overflow" },
      ].entries()) {
        await page.evaluate((o) => (window.outcome = o), outcome);
        await button("Start demo").click();
        await button("Stop").click();
        await page
          .getByText(
            outcome.status === "Partial"
              ? "Recording incomplete"
              : "Recording saved",
            { exact: true },
          )
          .waitFor();
        const folder = button("Open recording folder");
        await folder.click();
        assert.deepEqual(await page.evaluate(() => window.calls.slice(-2)), [
          [String(i + 1), "stop"],
          [String(i + 1), "open"],
        ]);
        if (outcome.repair) {
          await page.getByText(/Restoring on this device/).waitFor();
          assert.equal(await button("Back to home").count(), 0);
          if (i === 2) {
            await shot("repairing");
            await page.evaluate(() => {
              window.frame.repair = "Restored";
              window.frame.sequence++;
            });
            await page.getByText(/Transcript restored/).waitFor();
          } else {
            await button("Cancel restoration").click();
            await page.getByText(/Restoration cancelled/).waitFor();
          }
        }
        if (i === 1)
          await page.getByText(/Transcript incomplete.*fell behind/).waitFor();
        if (i === 4) {
          await page.getByText("Capture queue overflow").waitFor();
          assert.equal(
            await page.getByText(/Transcript incomplete/).count(),
            0,
          );
        }
        await page.getByText("01:11", { exact: true }).waitFor();
        await shot(["saved", "warning", "restored", "cancelled", "damage"][i]);
        await button("Back to home").click();
        await button("Start demo").waitFor();
      }
      await page.close();
    }
  console.log("Completion states passed");
} finally {
  await browser.close();
  await server.close();
}
