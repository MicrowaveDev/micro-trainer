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
                demo: !sessionStorage.welcome,
                root: "/temporary/Interviews",
                cards: [],
                speech: sessionStorage.welcome !== "unsupported",
              };
            if (cmd === "speech_files" && sessionStorage.welcome === "checking")
              return new Promise(
                (resolve) => (window.finishCheck = () => resolve(null)),
              );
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
                Object.assign(
                  window.frame,
                  window.outcome ?? { status: "Saved" },
                );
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
      await page.evaluate(
        () =>
          (window.outcome = {
            status: "Saved",
            recognition: { status: "Partial" },
            repair: "Running",
          }),
      );
      await button("Start demo").click();
      await page.getByText("Playing demo…").waitFor();
      await page.evaluate(() => {
        window.frame.turns = [
          {
            turnId: "skipped",
            revision: 1,
            text: "Unrelated comment",
            result: "Skipped",
            cards: [],
          },
        ];
        window.frame.sequence++;
      });
      await button("Ask ↵").and(page.locator(":enabled")).waitFor();
      assert.equal(await page.locator(".reading").innerText(), "Playing demo…");
      await button("Stop").click();
      await button("Cancel restoration").waitFor();
      await page.evaluate(() => {
        window.frame.repair = "timeout";
        window.frame.sequence++;
      });
      await page.getByText(/Could not restore the transcript/).waitFor();
      await page.getByText("Recording saved").waitFor();
      await button("Open recording folder").waitFor();
      await shot("repair-failed");
      await button("Back to home").click();

      await page.getByTestId("input-summary").click();
      await button("Audio input").click();
      await page
        .getByRole("dialog")
        .getByRole("button", { name: /Listen to the call/ })
        .click();
      await button("Done").click();
      await button("Record without transcription").click();
      await button("Start without transcription").click();
      await page.getByText("Recording without transcription").waitFor();
      assert.equal(await page.getByRole("meter").count(), 2);
      assert.doesNotMatch(
        await page.locator(".reading").innerText(),
        /Listening|enabled|below/,
      );
      await shot("audio-only");
      await page.evaluate(() => (window.outcome = { status: "Finalizing" }));
      await button("Stop").click();
      await page.getByText("Finalizing…").waitFor();
      assert.equal(await page.locator(".reading").innerText(), "");
      assert(await button("Stop").isDisabled());
      await shot("finalizing");
      await page.evaluate(() => {
        window.frame.status = "Failed";
        window.frame.error = "No audio written";
        window.frame.sequence++;
      });
      await page.getByText("Recording failed").waitFor();
      await page.getByText("No audio written").waitFor();
      await page.getByText("01:11", { exact: true }).waitFor();
      assert.equal(await button("Open recording folder").count(), 0);
      assert.equal(
        await page.getByText(/Recording saved|Transcript restored/).count(),
        0,
      );
      await page.getByText("Folder path").click();
      await page.getByText("/temporary/Interviews/session").waitFor();
      await shot("failed");
      await button("Back to home").click();
      await button("Start without transcription").waitFor();
      await page.reload();
      await button("Settings").click();
      await page.getByTestId("section-library").click();
      await button("Library source").click();
      await button("Ask GPT directly").click();
      await page
        .getByRole("switch", { name: "Allow direct GPT this session" })
        .click();
      await page.getByLabel("OpenAI API key").fill("mock-demo");
      await button("Done").click();
      const scope = await page.locator(".readiness").innerText();
      assert.match(scope, /demo audio only.*mic is off/);
      assert.doesNotMatch(
        await page.locator(".readiness").innerText(),
        /OpenAI|Charges/,
      );
      await button("Live suggestions details").click();
      assert.match(
        await page.getByRole("tooltip").innerText(),
        /OpenAI receives typed questions.*Charges may apply.*Scripted prompts stay local/,
      );
      await page.keyboard.press("Escape");
      assert.doesNotMatch(scope, /Call|Q&A pairs/);
      await shot("demo-direct");
      await button("Start demo").click();
      await page.getByText("Only typed questions go to GPT.").waitFor();
      await button("Stop").click();
      await button("Back to home").waitFor();
      await page.evaluate(() => (sessionStorage.welcome = "checking"));
      await page.reload();
      await page.getByText("Checking speech files…").waitFor();
      assert(await button("Set up speech").isDisabled());
      await button("Record without transcription").click();
      await page.getByText("Checking speech files…").waitFor();
      assert(await button("Start without transcription").isDisabled());
      await page.evaluate(() => window.finishCheck());
      await page.getByText("Transcription is off").waitFor();
      assert(await button("Start without transcription").isEnabled());
      await page.evaluate(() => (sessionStorage.welcome = "unsupported"));
      await page.reload();
      await page.getByText(/Speech recognition unavailable/).waitFor();
      assert.equal(await button("Set up speech").count(), 0);
      assert(await button("Try without recording").isEnabled());
      await shot("unsupported");
      await page.close();
    }
  console.log("Completion states passed");
} finally {
  await browser.close();
  await server.close();
}
