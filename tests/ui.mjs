import { checkSettings } from "./settings.mjs";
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
      window.shown = [];
      window.__TAURI_INTERNALS__ = {
        transformCallback: () => 1,
        invoke: async (cmd, args) => {
          window.commands.push(cmd === "control" ? args.action : cmd);
          if (cmd === "control" && args.action === "shown") {
            window.shown.push(args.data);
            if (window.paintTimes && args.data.turnId === "3")
              window.paintTimes[
                args.data.translated ? "translation" : "original"
              ] ??= Math.round(performance.now() - window.retrievedAt);
          }
          if (cmd === "control" && args.action === "retryTranslation") {
            const { index, field, attempt } = args.data;
            (window.retries ??= []).push(args.data);
            window.finishTranslation(index, field, { pending: attempt + 1 });
          }
          if (cmd === "init")
            return {
              cards,
              root: sessionStorage.noHome
                ? null
                : "/temporary/MicroTrainer/records",
              oldHome: "/temporary/MicroTrainer-recordings",
              legacyRoot: "/temporary/Documents/Micro Trainer/Interviews",
              speech: true,
              earlyAvailable: location.hash !== "#unsupported",
              demo: location.hash === "#demo",
            };
          if (cmd === "suggestion_files") {
            if (window.delayPack)
              await new Promise((resolve) => (window.restorePack = resolve));
            return sessionStorage.suggestions || null;
          }
          if (cmd === "install_suggestions") {
            args.progress.onmessage(100_000_000);
            return new Promise((resolve, reject) => {
              window.cancelPack = () => reject("Download cancelled");
              window.damagePack = () => reject("Verification failed");
              window.completePack = () =>
                resolve((sessionStorage.suggestions = "/temporary/managed"));
            });
          }
          if (cmd === "cancel_suggestions") window.cancelPack();
          if (cmd === "remove_suggestions") {
            if (window.removalFailure)
              throw "Removal incomplete. Check permissions and retry.";
            if (window.badPointer && !args.detach) return false;
            delete sessionStorage.suggestions;
            return true;
          }
          if (cmd === "speech_files") {
            if (location.hash === "#damaged")
              throw "Speech files missing or damaged. Download again.";
            return JSON.parse(sessionStorage.models ?? "null");
          }
          if (cmd === "install_speech") {
            args.progress.onmessage(75000000);
            return new Promise((resolve, reject) => {
              window.cancel = () => reject("Download cancelled");
              window.damage = () => reject("Checksum mismatch");
              window.complete = () => {
                const pair = {
                  model: "/fake/base.bin",
                  silero: "/fake/silero.bin",
                };
                sessionStorage.models = JSON.stringify(pair);
                resolve(pair);
              };
            });
          }
          if (cmd === "forget_speech") delete sessionStorage.models;
          if (cmd === "cancel_speech") window.cancel();
          if (cmd === "choose_path") {
            window.folderDialog = args.folder;
            return window.selection ?? null;
          }
          if (cmd === "devices") return ["Synthetic microphone"];
          if (cmd === "load") {
            if (args.origin === "https://reject.invalid")
              throw new Error("Rejected");
            if (args.import && args.import !== "bad") {
              const items = JSON.parse(args.import);
              if (items.length > 1 && items[0].blockKey === items[1].blockKey)
                throw new Error("Duplicate keys");
            }
            if (args.import === "[]" || args.import === "bad")
              throw new Error("Invalid card JSON");
            return {
              id: crypto.randomUUID(),
              search: !!args.token,
              cards: cards.map((c, i) =>
                i
                  ? c
                  : { ...c, senior: "Partial details.", example: undefined },
              ),
            };
          }
          if (cmd === "recover") {
            window.recoveryRoot = args.root;
            window.currentRoot = args.currentRoot;
            return [];
          }
          if (cmd === "start") {
            if (window.delayStart)
              await new Promise((resolve) => (window.releaseStart = resolve));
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
            if (args.options.mode === "typed") window.frame.status = "Typing";
            else if (window.holdArchive) {
              window.frame.status = "Preparing";
              delete window.frame.path;
            } else if (args.options.earlyPack && window.prepareEarly) {
              window.frame.status = "Preparing";
              delete window.frame.path;
            } else window.add(1);
            return sessionId;
          }
          if (cmd === "local_styles") {
            window.styleArgs = args;
            return new Promise((resolve) => {
              window.finishStyles = () =>
                resolve({
                  answer: "Кэш ускоряет чтение.",
                  senior: "Кэш экономит время, но данные могут устареть.",
                  example: "Допустим, магазин обновляет цены раз в минуту.",
                });
            });
          }
          if (cmd === "snapshot") return structuredClone(window.frame);
          if (cmd === "control" && args.action === "ask") {
            window.lastQuestion = args.data;
            if (window.frame.status === "Typing") window.add(1);
          }
          if (cmd === "control" && args.action === "stop") {
            if (window.delayStop)
              await new Promise((resolve) => (window.releaseStop = resolve));
            if (["Preparing", "Typing"].includes(window.frame.status)) {
              window.frame.status = "Idle";
              window.frame.turns = [];
              window.frame.sequence++;
              return;
            }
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
  await page.waitForFunction(
    () => window.recoveryRoot === "/temporary/MicroTrainer/records",
  );
  await page.evaluate(() => document.fonts.ready);
  const legacy = "/temporary/Documents/Micro Trainer/Interviews";
  for (const [key, path, expected] of [
    ["interviews", legacy, "records"],
    ["interviews", "/temporary/MicroTrainer-recordings", "records"],
    ["recordingRoot", "/temporary/MicroTrainer-recordings", "records"],
    [
      "recordingRootV2",
      "/temporary/MicroTrainer-recordings",
      "MicroTrainer-recordings",
    ],
    ["recordingRoot", "/temporary/Custom", "Custom"],
    ["interviews", "/temporary/Custom", "Custom"],
    ["recordingRoot", legacy, "Interviews"],
  ]) {
    await page.evaluate(
      ([key, path]) => localStorage.setItem(key, path),
      [key, path],
    );
    await page.reload();
    await page.waitForFunction((path) => window.recoveryRoot === path, path);
    assert.equal(
      await page.evaluate(() => window.currentRoot),
      expected === "records" ? "/temporary/MicroTrainer/records" : path,
    );
    await button("Settings").click();
    await page.getByTestId("section-audio").click();
    await page.getByText(expected, { exact: true }).first().waitFor();
    await page.evaluate((key) => localStorage.removeItem(key), key);
  }
  await page.reload();
  await page.waitForFunction(
    () => window.recoveryRoot === "/temporary/MicroTrainer/records",
  );
  // A worker ID alone must never replace the interrupted archive location.
  await page.evaluate(() => {
    location.hash = "demo";
    localStorage.termsVersion = "1";
    localStorage.recordingRoot = "/temporary/MicroTrainer-recordings";
  });
  for (const status of ["Failed", "Saved", "Partial"]) {
    await page.reload();
    await page.waitForFunction(
      () => window.recoveryRoot === "/temporary/MicroTrainer-recordings",
    );
    await button("Settings").click();
    await page.getByTestId("section-audio").click();
    await page.getByText("records", { exact: true }).waitFor();
    await page.evaluate(() => {
      window.holdArchive = true;
      window.selection = "/temporary/Chosen";
    });
    await button("Change · Recording folder").click();
    await page.waitForFunction(
      () => window.recoveryRoot === "/temporary/Chosen",
    );
    await button("Done").click();
    await toggle.click();
    await page.waitForFunction(() => window.commands.includes("snapshot"));
    assert.equal(
      await page.evaluate(() => localStorage.recordingRootV2),
      undefined,
    );
    await page.evaluate((status) => {
      window.frame.sequence++;
      window.frame.status = status;
      if (status === "Failed") window.frame.error = "Mock device unavailable";
      else window.frame.path = "/temporary/Chosen/test";
    }, status);
    if (status === "Failed") {
      await page.getByText(/Mock device unavailable/).waitFor();
      assert.equal(
        await page.evaluate(() => localStorage.recordingRootV2),
        undefined,
      );
    } else {
      await page.waitForFunction(
        () => localStorage.recordingRootV2 === "/temporary/Chosen",
      );
      await page.evaluate(() => delete localStorage.recordingRootV2);
    }
  }
  await page.evaluate(() => {
    localStorage.clear();
    location.hash = "";
  });
  await page.evaluate(() => (sessionStorage.noHome = "1"));
  await page.reload();
  await button("Settings").click();
  await page.getByTestId("section-audio").click();
  await page.getByText(/Home unavailable/).waitFor();
  assert.equal(await page.evaluate(() => window.recoveryRoot), undefined);
  await page.evaluate(() => delete sessionStorage.noHome);
  await page.reload();
  await page.waitForFunction(() => !!window.recoveryRoot);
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
  const agreement = page.getByLabel("Accept Terms of Use");
  const terms = page.getByRole("dialog", { name: "Terms of Use" });
  const review = button("Terms of Use");
  const accept = async () => {
    await agreement.click();
    assert.equal(await agreement.count(), 0);
  };
  const checkRecordingConsent = async () => {
    await page
      .getByText(/^(Records system audio|System audio) \+ mic$/)
      .waitFor();
    assert.equal(await page.getByRole("checkbox").count(), 1);
    assert(await toggle.isDisabled());
  };
  const prepareCall = async () =>
    button("Record without transcription").click();
  assert.equal(await toggle.count(), 0);
  assert.equal(await page.locator(".workspace .pick").count(), 2);
  await shot("setup");
  await page.emulateMedia({ colorScheme: "dark" });
  await page.locator("html[data-theme=dark]").waitFor();
  await checkContrast();
  await shot("setup-dark");
  const checkTabHover = async (width) => {
    const tabPositions = () =>
      page
        .locator("nav > button")
        .evaluateAll((rows) =>
          rows.map((el) => [el.offsetLeft, el.offsetWidth]),
        );
    const before = await tabPositions();
    for (const name of ["All Q&A", "Live"]) {
      const tab = button(name);
      await tab.hover();
      assert(
        await tab.evaluate((el) => {
          const hover = getComputedStyle(el, "::before");
          return (
            parseFloat(hover.left) < 0 &&
            parseFloat(hover.right) < 0 &&
            hover.backgroundColor !== "rgba(0, 0, 0, 0)"
          );
        }),
      );
      assert.deepEqual(await tabPositions(), before);
      await shot(
        "hover-" + (name === "Live" ? "live" : "library") + "-" + width,
      );
    }
    await page.mouse.move(1, 1);
  };
  await button("All Q&A").click();
  await checkTabHover(440);
  await button("Live").click();
  await page.emulateMedia({ colorScheme: "light" });
  await page.locator("html[data-theme=light]").waitFor();
  await prepareCall();
  assert.equal(await toggle.textContent(), "Start without transcription");
  assert(await toggle.isDisabled());
  assert(!(await agreement.isChecked()));
  assert.deepEqual(await page.evaluate(() => window.commands), [
    "init",
    "speech_files",
    "recover",
  ]);
  await page
    .getByText(/Transcription is off/)
    .first()
    .waitFor();
  assert.equal(await page.locator(".workspace .pick").count(), 2);
  const indicator = page.getByTestId("audio-mode");
  assert.equal(await indicator.count(), 0);
  const manageSources = async () => {
    await button("Company, role or topic").click();
    await button("Manage answer sources…").click();
    await page.locator("#library .pick:focus").waitFor();
  };
  const choose = async (label, value) => {
    if (label === "Audio input") {
      await button("Settings").click();
      await page.getByTestId("section-audio").click();
    }
    await button(label).click();
    if (label === "Audio input" || label === "Library source") {
      const count = label === "Audio input" ? 4 : 7;
      const options = page.locator("dialog[open] .options");
      assert.equal(await options.getByRole("button").count(), count);
      assert(
        await options.evaluate((el, n) => el.clientHeight >= 30 * n, count),
      );
      await shot(label === "Audio input" ? "mode" : "library-source");
    }
    const option = page
      .getByRole("dialog")
      .getByRole("button", { name: value });
    await (
      label === "Company, role or topic"
        ? option.and(page.getByTestId("active-topic"))
        : option
    ).click();
    if (label === "Audio input") await button("Done").click();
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
  assert.equal(await indicator.textContent(), "Demo");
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
  await checkTabHover(360);
  await choose("Company, role or topic", /All topics/);
  await choose("Audio input", /Listen to the call/);
  assert.equal(await indicator.count(), 0);
  await button("Live").click();
  await page.mouse.move(1, 1);
  await shot("welcome-small");
  await prepareCall();
  assert.equal(await toggle.textContent(), "Start without transcription");
  assert(await toggle.isDisabled());
  await button("Back").click();
  await prepareCall();
  await checkRecordingConsent();
  await button("All Q&A").click();
  await shot("permissions");
  await button("Live").click();
  await shot("setup-small");
  await shot("first-run-360");
  const startGeometry = () =>
    toggle.evaluate((button) => {
      const box = button.getBoundingClientRect();
      const range = document.createRange();
      range.selectNodeContents(button);
      const text = range.getBoundingClientRect();
      return {
        x: box.x,
        y: box.y,
        height: box.height,
        width: box.width,
        center: Math.round(text.x + text.width / 2),
        baseline: text.bottom,
      };
    });
  const initialStart = await startGeometry();
  assert.equal(initialStart.center, 180);
  await fits();
  assert(
    await page
      .locator(".bar .tag span")
      .evaluate((el) => el.scrollWidth <= el.clientWidth),
  );

  const section = (name) => page.getByTestId("section-" + name);
  const expand = async (name) => {
    await section(name).click();
    assert.equal(
      await page.locator(".group-title[aria-expanded=true]").count(),
      1,
    );
    await fits();
  };
  const selectPath = async (name, path, folder = false) => {
    await page.evaluate((value) => (window.selection = value), path);
    await button(name).click();
    assert.equal(await page.evaluate(() => window.folderDialog), folder);
  };
  await button("Settings").click();
  assert.equal(
    await page.locator(".group-title[aria-expanded=false]").count(),
    5,
  );
  for (const width of [440, 360]) {
    await page.setViewportSize({ width, height: width === 440 ? 540 : 460 });
    for (const colorScheme of ["dark", "light"]) {
      await page.emulateMedia({ colorScheme });
      await page.locator("html[data-theme=" + colorScheme + "]").waitFor();
      await fits();
      await shot("settings-" + colorScheme + "-" + width);
      assert(
        await page.locator(".groups").evaluate((card) => {
          const bounds = card.getBoundingClientRect();
          return Array.from(card.querySelectorAll(".group-title")).every(
            (row) => {
              const box = row.getBoundingClientRect();
              return (
                box.left === bounds.left + card.clientLeft &&
                box.width === card.clientWidth
              );
            },
          );
        }),
      );
      await button("Done").focus();
      await page.keyboard.press("Tab");
      await section("appearance").hover();
      assert(
        await page.locator(".groups").evaluate((card) => {
          const painted = Array.from(
            card.querySelectorAll(".group-title"),
          ).filter(
            (row) =>
              getComputedStyle(row).backgroundColor !== "rgba(0, 0, 0, 0)",
          );
          if (painted.length !== 1 || !painted[0].matches(":hover"))
            return false;
          const style = getComputedStyle(painted[0]);
          return (
            style.backgroundClip === "padding-box" &&
            parseFloat(style.borderWidth) > 0
          );
        }),
      );
      await shot("last-row-" + colorScheme + "-" + width);
      await page.mouse.move(1, 1);
      await button("Done").focus();
      await page.keyboard.press("Tab");
      assert(
        await section("speech").evaluate((el) => {
          const style = getComputedStyle(el);
          return (
            el.matches(":focus-visible") &&
            style.outlineStyle === "none" &&
            style.backgroundColor !== "rgba(0, 0, 0, 0)"
          );
        }),
      );
      await page.keyboard.press("Enter");
      assert.equal(
        await section("speech").getAttribute("aria-expanded"),
        "true",
      );
      await fits();
      assert(
        await page
          .locator(".settings")
          .evaluate((el) => el.scrollHeight <= el.clientHeight + 1),
      );
      await shot("speech-" + colorScheme + "-" + width);
      await page.locator("#advanced summary").click();
      await button("Speech model details").hover();
      const tip = page.getByRole("tooltip");
      await tip.waitFor();
      assert(
        await tip.evaluate((el) => {
          const style = getComputedStyle(el);
          const box = el.getBoundingClientRect();
          const rgb = style.backgroundColor.match(/\d+/g).map(Number);
          return (
            rgb.slice(0, 3).every((channel) => channel < 80) &&
            style.borderTopStyle === "solid" &&
            box.left >= 0 &&
            box.right <= innerWidth &&
            box.bottom <= innerHeight
          );
        }),
      );
      await shot("hint-" + colorScheme + "-" + width);
      await page.keyboard.press("Escape");
      await page.locator("#advanced summary").click();
      await section("speech").click();
    }
  }
  await button("Keyboard shortcuts").click();
  await shot("shortcuts");
  assert(
    await page
      .locator(".keys")
      .evaluate((el) => el.scrollHeight <= el.clientHeight + 1),
  );
  await page.getByRole("dialog").waitFor();
  await page.keyboard.press("Escape");
  await button("Done").click();
  await button("All Q&A").click();
  await button("Review Terms of Use").click();
  await review.click();
  await terms.waitFor();
  await terms.getByText(/selected company tag/).waitFor();
  await shot("terms-first");
  await page.keyboard.press("Escape");
  await terms.waitFor({ state: "hidden" });
  assert(await review.evaluate((el) => document.activeElement === el));
  assert(await toggle.isDisabled());
  await accept();
  assert(await toggle.isEnabled());
  await shot("manual");
  assert.deepEqual(await startGeometry(), initialStart);
  await button("Set up speech recognition →").click();
  await page.locator("#download:focus").waitFor();
  await page.locator("#advanced summary").click();
  const help = button("Speech model details");
  await help.hover();
  await page.getByRole("tooltip").waitFor();
  await page.keyboard.press("Escape");
  assert.equal(await page.getByRole("tooltip").count(), 0);
  await help.focus();
  await page.getByRole("tooltip").waitFor();
  await page.keyboard.press("Escape");
  await help.click();
  await page.getByRole("tooltip").waitFor();
  await page.keyboard.press("Escape");
  const longModelPath = "/mock/" + "long-folder".repeat(12) + "/model.bin";
  await selectPath("Choose file · Speech model", longModelPath);
  await selectPath("Change · Speech model", null);
  await help.hover();
  const pathTip = page.getByRole("tooltip");
  await pathTip.waitFor();
  assert((await pathTip.textContent()).includes(longModelPath));
  assert(await pathTip.evaluate((el) => el.scrollWidth <= el.clientWidth));
  await page.keyboard.press("Escape");
  await page.getByText("model.bin", { exact: true }).waitFor();
  await button("Clear files").click();
  assert(
    !(await page.evaluate(() => window.commands.includes("forget_speech"))),
  );
  await selectPath("Choose file · Speech model", "/mock/model.bin");
  await button("Done").click();
  assert(await toggle.isDisabled());
  await button("Add the Silero model").click();
  await page.locator("#silero:focus").waitFor();
  await selectPath("Choose file · Pause detection", "/mock/silero.bin");
  await expand("audio");
  assert.match(await section("speech").innerText(), /Files selected/);
  await button("Mic").click();
  assert(!(await page.evaluate(() => window.commands.includes("devices"))));
  await button("Refresh microphones").click();
  await button("Synthetic microphone").waitFor();
  await page.keyboard.press("Escape");
  assert(await page.getByText(/may sync via/).isVisible());
  await shot("audio-small");
  await button("Done").click();
  assert.equal(await toggle.textContent(), "Start session");
  assert(await toggle.isEnabled());
  await page.getByRole("heading", { name: "Start recording" }).waitFor();
  await shot("ready");
  assert.deepEqual(await startGeometry(), initialStart);
  await choose("Audio input", /WAV replay/);
  assert.equal(await indicator.textContent(), "WAV replay");
  await shot("replay-mode");
  assert(await toggle.isDisabled());
  assert.equal(await toggle.textContent(), "Play replay");
  await choose("Audio input", /Listen to the call/);
  assert.equal(await indicator.count(), 0);
  assert.equal(await agreement.count(), 0);
  await button("Settings").click();
  await shot("settings");
  await expand("appearance");
  await choose("Theme", "Dark");
  await button("Increase font").click();
  await expand("library");
  await page
    .locator("#library")
    .getByText(/52 cards/)
    .waitFor();
  await shot("sample-library");
  await choose("Library source", "Record only");
  await button("Done").click();
  assert.equal(await toggle.textContent(), "Record");
  assert.equal(await button("Company, role or topic").count(), 0);
  assert.equal(
    await page.getByTestId("source-summary").innerText(),
    "Record only",
  );
  await shot("dark");
  await fits();
  await button("Settings").click();
  await expand("library");
  await choose("Library source", "Memora · search");
  await page.locator("[name=origin]").fill("https://mock.invalid");
  await page.locator("[name=password]").fill("mock-password");
  await page.locator("[name=token]").fill("mock-token");
  await expand("appearance");
  await expand("library");
  assert.equal(await page.locator("[name=token]").inputValue(), "mock-token");
  await button("Load library").click();
  await page.getByRole("status").filter({ hasText: "cards" }).waitFor();
  await shot("memora");
  await button("Done").click();
  assert(await toggle.isEnabled());
  const beforeTag = await page.evaluate(() => window.commands.length);
  await choose("Company, role or topic", /micro1/i);
  assert.equal(await page.locator(".permissions").count(), 0);
  assert.match(
    await page.getByTestId("source-summary").getAttribute("title"),
    /company tag/,
  );
  assert.equal(await page.getByRole("checkbox").count(), 0);
  await fits();
  assert.match(
    await page.locator(".readiness").innerText(),
    /Memora receives questions.*company tag.*External embeddings/,
  );
  await shot("company-selected");
  await page.setViewportSize({ width: 440, height: 540 });
  await fits();
  await shot("company-selected-440");
  await page.setViewportSize({ width: 360, height: 460 });
  await button("All Q&A").click();
  assert.equal(await page.getByTestId("library").locator("details").count(), 1);
  await page.getByTestId("library").locator("summary").click();
  await page
    .getByTestId("library")
    .getByText(/Partial details/)
    .waitFor();
  await choose("Company, role or topic", /All topics/);
  await button("Live").click();

  await choose("Company, role or topic", /micro1/i);
  assert.equal(await page.evaluate(() => window.commands.length), beforeTag);
  await toggle.click();
  await page.getByText("Question 1", { exact: true }).waitFor();
  assert(
    await page.evaluate(
      () =>
        window.options.allow &&
        window.options.consent &&
        window.options.tag === "company:micro1" &&
        !("shareCompany" in window.options),
    ),
  );
  await toggle.click();
  await button("Back to home").click();
  await choose("Company, role or topic", /All topics/);
  await choose("Audio input", /Demo/);
  assert.equal(await indicator.textContent(), "Demo");
  assert(await toggle.isEnabled());
  await page.evaluate(() => (location.hash = "demo"));
  await page.reload();
  await page.waitForFunction(
    () => window.recoveryRoot === "/temporary/MicroTrainer/records",
  );
  assert.equal(await toggle.textContent(), "Start demo");
  assert(await toggle.isEnabled());
  assert.deepEqual(await page.evaluate(() => window.commands), [
    "init",
    "speech_files",
    "recover",
  ]);
  await page.setViewportSize({ width: 440, height: 540 });
  await button("Settings").click();
  await expand("appearance");
  await choose("Theme", "Light");
  await expand("assistance");
  const gpt = page.getByRole("switch", { name: "Ask GPT if no match" });
  assert.equal(await gpt.isChecked(), false);
  await gpt.click();
  await button("Done").click();
  assert.equal(await toggle.isDisabled(), true);
  await button("Add the OpenAI API key").click();
  await page.locator('[aria-label="OpenAI API key"]:focus').waitFor();
  await page.getByLabel("OpenAI API key").fill("mock-only");
  await button("Done").click();
  assert.match(await page.getByTestId("source-summary").innerText(), /GPT/);
  assert.doesNotMatch(
    await page.locator(".readiness").innerText(),
    /OpenAI|Charges/,
  );
  await button("Live suggestions details").click();
  assert.match(
    await page.getByRole("tooltip").innerText(),
    /OpenAI receives unmatched typed questions.*Charges may apply/,
  );
  await page.keyboard.press("Escape");
  const language = button("Interview language");
  assert.equal(await language.textContent(), "Auto language");
  await choose("Interview language", "Русский");
  assert.deepEqual(await page.evaluate(() => ({ ...localStorage })), {
    termsVersion: "1",
    theme: "light",
    font: "18",
    topic: "",
    language: "ru",
    recordingRootV2: "/temporary/MicroTrainer/records",
  });
  await toggle.click();
  await page.getByText("Question 1", { exact: true }).waitFor();
  assert.equal(await page.evaluate(() => window.options.language), "ru");
  assert.equal(await page.evaluate(() => window.options.gpt), true);
  await button("Settings").click();
  assert.equal(await button("Audio input").count(), 0);
  assert.equal(await page.locator(".group-title").count(), 1);
  await expand("appearance");
  await page.getByRole("switch", { name: "Always on top" }).click();
  await shot("appearance-live");
  assert(await page.evaluate(() => window.commands.includes("pin")));
  assert(await toggle.isVisible());
  await button("Done").click();
  await page.evaluate(() => {
    window.frame.elapsedMs = 3661000;
    window.frame.sequence++;
  });
  await page.getByText(/1:01:01/).waitFor();
  await page.evaluate(() => {
    window.frame.turns[0].text = "What is a cache?";
    window.frame.turns[0].language = "en";
    window.frame.sequence++;
  });
  await page.locator(".reading h2").getByText("What is a cache?").waitFor();
  await shot("simple");
  const visibleAnswer = () => page.locator(".reading article").innerText();
  const simple = await visibleAnswer();
  await page.keyboard.press("2");
  assert.match(await visibleAnswer(), /invalidation/);
  await shot("senior");
  await button("Example").click();
  assert.match(await visibleAnswer(), /Suppose a store/);
  await shot("example");
  await page.keyboard.press("1");
  assert.equal(await visibleAnswer(), simple);
  const headings = page.locator(".reading .match");
  const checkMatch = async (count, index) => {
    await headings.nth(count - 1).waitFor();
    assert.deepEqual(
      await headings.evaluateAll((rows) =>
        rows.map((row) => [
          row.ariaExpanded,
          row.ariaDisabled,
          document.getElementById(row.getAttribute("aria-controls")).hidden,
        ]),
      ),
      Array.from({ length: count }, (_, i) => [
        String(i === index),
        String(i === index),
        i !== index,
      ]),
    );
    assert.equal(await page.locator(".reading article").count(), 1);
    assert.equal(
      await headings.nth(index).locator("small").innerText(),
      index + 1 + "/" + count,
    );
  };
  const painted = () =>
    page.evaluate(
      () =>
        new Promise((resolve) =>
          requestAnimationFrame(() => requestAnimationFrame(() => resolve())),
        ),
    );
  const checkShown = async (index, field, revision = 1) => {
    await painted();
    const event = await page.evaluate(() => window.shown.at(-1));
    const { documentKey, blockKey } = await page.evaluate(
      (index) => window.frame.turns[0].cards[index],
      index,
    );
    assert.deepEqual(event, {
      documentKey,
      blockKey,
      translated: false,
      ...(event.rewrite ? { rewrite: await visibleAnswer() } : {}),
      turnId: "1",
      revision,
      index,
      field,
    });
  };
  await checkMatch(2, 0);
  await checkShown(0, "answer");
  await page.evaluate(() => {
    const cards = window.frame.turns[0].cards;
    cards.push({
      documentKey: "mock",
      blockKey: cards[0].blockKey,
      question: cards[0].question,
      tags: ["orbit"],
      answer: "Only one prepared body.",
      senior: "Partial details.",
    });
    window.frame.sequence++;
    window.shown = [];
    window.beforeMatches = window.commands.length;
  });
  await checkMatch(3, 0);
  assert.match(await headings.first().innerText(), /fern/);
  assert.match(await headings.last().innerText(), /orbit/);
  await headings.last().click();
  await checkMatch(3, 2);
  assert.equal(await visibleAnswer(), "Only one prepared body.");
  assert.equal(await button("Simple").count(), 0);
  assert.equal(await button("Generate styles").count(), 0);
  await checkShown(2, "answer");
  await page.keyboard.press("Enter");
  await page.keyboard.press("ArrowRight");
  await checkMatch(3, 2);
  await headings.nth(1).click();
  await checkShown(1, "answer");
  assert.deepEqual(
    await page.evaluate(() => window.shown.map((v) => v.index)),
    [2, 1],
  );
  await page.keyboard.press("ArrowLeft");
  await page.keyboard.press("2");
  await checkShown(0, "senior");
  await headings.last().press("Space");
  await checkMatch(3, 2);
  await page.keyboard.press("ArrowLeft");
  await checkMatch(3, 1);
  assert(await headings.nth(1).evaluate((el) => el === document.activeElement));
  assert.match(await visibleAnswer(), /synchronized spikes/);
  await checkShown(1, "senior");
  await page.evaluate(() => {
    const cards = window.frame.turns[0].cards;
    cards[2].tags = cards[0].tags;
    cards.reverse();
    cards.push(cards.splice(1, 1)[0]);
    window.frame.sequence++;
  });
  await headings.last().locator("small").waitFor();
  await checkMatch(3, 2);
  assert.match(await headings.first().innerText(), /mock\/b0/);
  assert.match(await headings.nth(1).innerText(), /guide\/b0/);
  await checkShown(2, "senior");
  await page.evaluate(async () => {
    window.shown = [];
    const rows = document.querySelectorAll(".match");
    rows[0].click();
    await new Promise((resolve) => requestAnimationFrame(resolve));
    rows[1].click();
  });
  await checkShown(1, "senior");
  assert.deepEqual(
    await page.evaluate(() => window.shown.map((v) => v.index)),
    [1],
  );
  await headings.last().press("Enter");
  assert.deepEqual(
    await page.evaluate(() =>
      window.commands
        .slice(window.beforeMatches)
        .filter((c) => !["snapshot", "shown"].includes(c)),
    ),
    [],
  );
  await page.evaluate(() => {
    window.add(2);
    window.add(3);
  });
  await button("New question").waitFor();
  await page
    .getByText(/synchronized spikes/)
    .first()
    .waitFor();
  await shot("live");
  await button("New question").click();
  await page.getByText("Question 3", { exact: true }).waitFor();
  await page.keyboard.press("Alt+ArrowUp");
  await page.getByText("Question 2", { exact: true }).waitFor();
  await page.keyboard.press("Alt+ArrowUp");
  await page
    .getByText(/synchronized spikes/)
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
  const tabPositions = () =>
    page.locator("nav > button").evaluateAll((buttons) =>
      buttons.map((button) => {
        const { x, y } = button.getBoundingClientRect();
        return [x, y];
      }),
    );
  const beforeUnread = await tabPositions();
  await page.evaluate(() => window.add(4));
  await button("Live ●").waitFor();
  assert.deepEqual(await tabPositions(), beforeUnread);
  await shot("library");
  await button("Live ●").click();
  assert.deepEqual(await tabPositions(), beforeUnread);
  await button("All Q&A").click();
  assert.equal(await search.inputValue(), "evaluate");
  assert.equal(await library.locator("details[open]").count(), 1);
  assert.equal(await library.evaluate((el) => el.scrollTop), 180);
  await toggle.click();
  const savedFolder = button("Open recording folder");
  await savedFolder.waitFor();
  await page.getByText("Recording saved", { exact: true }).waitFor();
  await page.getByText("1:01:01", { exact: true }).waitFor();
  const path = page.getByText("/temporary/Interviews/example", { exact: true });
  assert(!(await path.isVisible()));
  await shot("saved");
  const disclosure = page.getByText("Folder path", { exact: true });
  await disclosure.focus();
  await page.keyboard.press("Enter");
  await path.waitFor();
  assert(!(await page.evaluate(() => window.commands.includes("open"))));
  await disclosure.click();
  await savedFolder.click();
  assert(await page.evaluate(() => window.commands.includes("open")));
  await button("Back to home").click();
  await button("Settings").click();
  await expand("assistance");
  await page.getByRole("switch", { name: "Generate answer styles" }).click();
  await page.getByLabel("Local answer style model").fill("mock-local");
  await button("Done").click();
  await toggle.click();
  await page.getByText("Question 1", { exact: true }).waitFor();
  assert.equal(await page.evaluate(() => window.options.key), "");
  await checkMatch(2, 0);
  assert.equal(await visibleAnswer(), simple);
  assert.equal(await button("Generate styles").count(), 0);
  await button("Example").click();
  await page
    .locator(".reading")
    .getByText(/Hypothetical example|Гипотетический пример/)
    .first()
    .waitFor();
  assert(
    !(await page.evaluate(() => window.commands.includes("local_styles"))),
  );
  await headings.last().click();
  await button("Senior").click();
  await page.evaluate(() => {
    window.frame.turns[0].revision++;
    window.frame.sequence++;
  });
  await headings.first().locator("small").waitFor();
  assert.equal(await visibleAnswer(), simple);
  await checkShown(0, "answer", 2);
  await headings.last().click();
  await page.evaluate(() => {
    window.frame.turns[0].text = "Что такое кэш?";
    window.frame.turns[0].translateAnswers = true;
    window.frame.turns[0].language = "ru";
    window.frame.turns[0].cards = [
      {
        documentKey: "mock",
        blockKey: "plain",
        question: "Что такое кэш?",
        tags: [],
        answer: "A cache stores data for reuse.",
        translations: { answer: "Кэш хранит данные для повторного чтения." },
      },
    ];
    window.frame.sequence++;
  });
  await button("Show translation").click();
  await page.getByText("Translated · RU", { exact: true }).waitFor();
  assert.equal(await headings.count(), 0);
  assert.equal(
    await page.locator(".reading").getByText("Что такое кэш?").count(),
    1,
  );
  await button("Settings").click();
  await expand("appearance");
  await choose("Theme", "Dark");
  await button("Done").click();
  await page.setViewportSize({ width: 360, height: 460 });
  await fits();
  await page.waitForTimeout(200);
  await shot("live-dark");
  assert.equal(await button("Simple").count(), 0);
  await page.evaluate(() => {
    window.frame.turns[0].cards[0].senior = "Partial details.";
    window.frame.sequence++;
  });
  await button("Generate styles").waitFor({ state: "detached" });
  assert(
    !(await page.evaluate(() => window.commands.includes("local_styles"))),
  );
  await page.evaluate(() => {
    delete window.frame.turns[0].cards[0].senior;
    window.frame.sequence++;
  });
  await button("Generate styles").click();
  assert.deepEqual(await page.evaluate(() => window.styleArgs), {
    model: "mock-local",
    text: "Кэш хранит данные для повторного чтения.",
    language: "ru",
  });
  await page.evaluate(() => window.add(2));
  await button("New question").waitFor();
  await page.evaluate(() => {
    window.frame.turns[0].cards.push(window.frame.turns[1].cards[0]);
    window.frame.sequence++;
  });
  await headings.last().click();
  await page.evaluate(() => window.finishStyles());
  await painted();
  assert.equal(await visibleAnswer(), simple);
  assert.equal(await button("Original").count(), 0);
  await headings.first().click();
  await button("Original").waitFor();
  assert.equal(
    await visibleAnswer(),
    "Кэш хранит данные для повторного чтения.",
  );
  await button("Example").click();
  assert.match(await visibleAnswer(), /Допустим/);
  await checkShown(0, "answer", 2);
  await headings.last().click();
  await headings.first().click();
  assert.match(await visibleAnswer(), /Допустим/);
  await shot("local-example");
  await fits();
  await button("Original").click();
  assert.match(await visibleAnswer(), /Кэш хранит/);
  await page.getByLabel("Question", { exact: true }).fill("Manual test");
  await page.keyboard.press("Control+Enter");
  assert(await page.evaluate(() => window.commands.includes("ask")));
  await page.evaluate(() => {
    window.frame.turns[1].cards[0].answer = "long".repeat(900);
    window.frame.sequence++;
  });
  await page
    .locator(".reading article")
    .getByText(/longlong/)
    .waitFor();
  await fits();
  await page.getByLabel("Question", { exact: true }).blur();
  // Wait for the browser to dispatch scroll before exercising style restoration.
  await page.locator(".reading").evaluate((el) => {
    window.readingScrolled = false;
    el.addEventListener(
      "scroll",
      () => {
        window.readingScrolled = true;
      },
      { once: true },
    );
  });
  await page.keyboard.press("ArrowDown");
  await page.waitForFunction(
    () =>
      window.readingScrolled &&
      document.querySelector(".reading").scrollTop > 0,
  );
  const offset = await page.locator(".reading").evaluate((el) => el.scrollTop);
  await page.keyboard.press("2");
  assert.equal(
    await page.locator(".reading").evaluate((el) => el.scrollTop),
    0,
  );
  await page.keyboard.press("1");
  assert.equal(
    await page.locator(".reading").evaluate((el) => el.scrollTop),
    offset,
  );
  await page.evaluate(() => {
    Object.assign(window.frame.turns[1], {
      revision: 2,
      text: "Какая столица Перу?",
      result: "Waiting for GPT…",
      cards: [],
      language: "ru",
    });
    window.frame.sequence++;
  });
  await page.getByText("Waiting for GPT…").waitFor();
  assert.equal(await headings.count(), 0);
  await page.evaluate(() => {
    Object.assign(window.frame.turns[1], {
      result: "GPT",
      suggestion: {
        answer: "Столица Перу — Лима.",
        senior: "Лима — административный центр Перу.",
        example: "Допустим, нужно отметить столицу Перу на карте. Это Лима.",
      },
    });
    window.frame.sequence++;
  });
  await page.getByText("GPT · RU").waitFor();
  await page.getByText("Столица Перу — Лима.").waitFor();
  await button("Senior").click();
  assert.match(await visibleAnswer(), /административный/);
  await button("Example").click();
  assert.match(await visibleAnswer(), /на карте/);
  await shot("gpt-example");
  await page.evaluate(() => {
    const turn = window.frame.turns[1];
    turn.revision = 1;
    turn.suggestion = null;
    turn.cards = window.frame.turns[0].cards;
    window.frame.elapsedMs = 7200000;
    window.frame.sequence++;
  });
  await page.getByText("2:00:00").waitFor();
  assert.match(await visibleAnswer(), /на карте/);
  const calls = await page.evaluate(() => window.commands.length);
  for (const result of ["No matches", "Library unavailable"]) {
    await page.evaluate((result) => {
      Object.assign(window.frame.turns[1], { revision: 3, cards: [], result });
      window.frame.sequence++;
    }, result);
    await page.locator(".reading p").getByText(result).waitFor();
    assert.equal(await headings.count(), 0);
    assert.equal(await page.locator(".reading article").count(), 0);
  }
  assert.deepEqual(
    await page.evaluate(
      (start) => window.commands.slice(start).filter((c) => c !== "snapshot"),
      calls,
    ),
    [],
  );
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
  await page.getByText("Recording incomplete", { exact: true }).waitFor();
  await shot("partial");
  await savedFolder.waitFor();
  // Simulate an interrupted capture with mock IPC only.
  await page.evaluate(() => (location.hash = ""));
  await page.reload();
  await page.waitForFunction(
    () => window.recoveryRoot === "/temporary/MicroTrainer/records",
  );
  await prepareCall();
  const archive = "/temporary/Custom archive";
  await button("Settings").click();
  await expand("audio");
  await selectPath("Change · Recording folder", archive, true);
  assert.equal(await page.evaluate(() => window.recoveryRoot), archive);
  await expand("assistance");
  await gpt.click();
  await page.getByLabel("OpenAI API key").fill("mock-recovery-key");
  await button("Done").click();
  assert.equal(await agreement.count(), 0);
  await page.evaluate(() => (window.rejectStart = true));
  await toggle.click();
  await page
    .getByRole("alert")
    .getByText(/Mock start rejected/)
    .waitFor();
  assert.equal(
    await page.evaluate(() => localStorage.recordingRootV2),
    "/temporary/MicroTrainer/records",
  );
  await page.evaluate(() => (window.rejectStart = false));
  await toggle.click();
  await page.getByText("Question 1", { exact: true }).waitFor();
  assert.deepEqual(await page.evaluate(() => ({ ...localStorage })), {
    termsVersion: "1",
    theme: "dark",
    font: "18",
    topic: "",
    language: "ru",
    recordingRootV2: archive,
  });
  await page.reload();
  await page.waitForFunction((path) => window.recoveryRoot === path, archive);
  assert.equal(await page.getByText(archive).count(), 0);
  assert.equal(await page.getByText(/may sync via/).count(), 0);
  assert.equal(await page.evaluate(() => window.recoveryRoot), archive);
  assert.deepEqual(await page.evaluate(() => window.commands), [
    "init",
    "speech_files",
    "recover",
  ]);
  await prepareCall();
  assert.equal(await agreement.count(), 0);
  assert(await toggle.isEnabled());
  await button("Settings").click();
  await expand("assistance");
  assert(!(await gpt.isChecked()));
  assert.equal(await page.getByLabel("OpenAI API key").count(), 0);
  await gpt.click();
  await expand("library");
  assert.match(await section("assistance").innerText(), /Set up/);
  await choose("Library source", "Local JSON");
  await expand("audio");
  assert.match(await section("library").innerText(), /Local JSON/);
  await expand("library");
  const upload = (data) =>
    page.locator('input[type="file"]').setInputFiles({
      name: data === "unreadable" ? "unreadable.json" : "test.json",
      mimeType: "application/json",
      buffer: Buffer.from(data),
    });
  await button("Import cards").focus();
  const chooser = page.waitForEvent("filechooser");
  await page.keyboard.press("Enter");
  await (await chooser).setFiles([]);
  await button("Import cards").waitFor();
  await page.getByText("JSON format example").click();
  await page.locator("#library code").waitFor();
  await page.getByText("JSON format example").click();
  await upload("bad");
  await page.getByRole("alert").filter({ hasText: "Import failed" }).waitFor();
  await expand("appearance");
  assert.match(await section("library").innerText(), /JSON · Error/);
  await expand("library");
  await upload(readFileSync("contracts/cards.json"));
  await page.getByRole("status").filter({ hasText: "cards" }).waitFor();
  assert.match(await section("suggestions").innerText(), /Manual entry/);
  await expand("suggestions");
  assert.equal(await button("Answer timing").count(), 0);
  await page.getByText(/Local typing works without/).waitFor();
  await page.locator("#suggestion-setup > summary").waitFor();
  await shot("manual-local");
  await expand("assistance");
  assert.match(await section("library").innerText(), /JSON · [0-9]+/);
  assert(!(await gpt.isChecked()));
  await shot("assistance");
  const translate = page.getByRole("switch", { name: "Translate answers" });
  const translation = page.getByLabel("Local translation model");
  assert.equal(await translation.count(), 0);
  await translate.click();
  await expand("speech");
  assert.match(await section("assistance").innerText(), /Set up/);
  await expand("assistance");
  await translation.fill("mock-translation");
  await page.getByRole("switch", { name: "Generate answer styles" }).click();
  await page.getByLabel("Local answer style model").fill("mock-rewrite");
  await gpt.click();
  await fits();
  await page.waitForFunction(
    () =>
      document
        .querySelector('[aria-label="OpenAI API key"]')
        ?.getBoundingClientRect().bottom <=
      innerHeight + 1,
  );
  await shot("assistance-expanded");
  await translate.click();
  assert.equal(await translation.count(), 0);
  assert.equal(
    await page.getByLabel("Local answer style model").inputValue(),
    "mock-rewrite",
  );
  await page.getByLabel("OpenAI API key").fill("mock-reset");
  await gpt.click();
  await gpt.click();
  assert.equal(await page.getByLabel("OpenAI API key").inputValue(), "");
  assert.deepEqual(await page.evaluate(() => window.commands), [
    "init",
    "speech_files",
    "recover",
    "load",
    "load",
    "suggestion_files",
  ]);
  await page.evaluate(() => {
    localStorage.clear();
    localStorage.termsVersion = "outdated";
    location.hash = "";
  });
  await page.reload();
  await manageSources();
  await button("Done").click();
  await accept();
  await page.getByTestId("try").click();
  const question = page.getByLabel("Question", { exact: true });
  await page.getByText("Text only · No recording").waitFor();
  assert.equal(await question.inputValue(), "What is a cache?");
  assert.equal(
    await page.locator(".reading").innerText(),
    "Edit the sample or press Enter to ask.",
  );
  await shot("sample-practice");
  await page.locator(".ask button:enabled").waitFor();
  await question.press("Enter");
  await page.locator(".reading article").waitFor();
  await shot("sample-result");
  assert.equal(
    await page.evaluate(() => window.lastQuestion),
    "What is a cache?",
  );
  assert(
    await page.evaluate(
      () =>
        window.options.mode === "typed" &&
        !window.options.earlyPack &&
        !window.options.key &&
        !window.options.root &&
        !window.options.model &&
        !window.options.gpt &&
        !localStorage.recordingRootV2,
    ),
  );
  await toggle.click();
  await button("Try without recording").waitFor();
  assert.equal(await page.evaluate(() => localStorage.language), "auto");
  await choose("Audio input", /Type questions/);
  await button("Start typing").waitFor();
  await manageSources();
  await button("Library source").click();
  assert.equal(await button("Record only").count(), 0);
  await button("Ask GPT directly").click();
  const allowDirect = page.getByRole("switch", {
    name: "Allow direct GPT this session",
  });
  assert(!(await allowDirect.isChecked()));
  assert.equal(await gpt.count(), 0);
  await button("Done").click();
  assert(await toggle.isDisabled());
  await button("Review GPT access").click();
  await allowDirect.click();
  await page.getByLabel("OpenAI API key").fill("mock-direct");
  await button("Done").click();
  await page.getByTestId("input-summary").click();
  await page.locator("#audio .pick:focus").waitFor();
  await button("Audio input").click();
  await button("Listen to the call").click();
  await button("Audio input").click();
  await button("Type questions").click();
  await button("Done").click();
  await button("Review GPT access").click();
  await allowDirect.click();
  assert.equal(await page.getByLabel("OpenAI API key").inputValue(), "");
  await page.getByLabel("OpenAI API key").fill("mock-direct");
  const matrix = async (name) => {
    for (const width of [360, 440]) {
      await page.setViewportSize({ width, height: width === 360 ? 460 : 540 });
      for (const colorScheme of ["dark", "light"]) {
        await page.emulateMedia({ colorScheme });
        await page.locator("html[data-theme=" + colorScheme + "]").waitFor();
        await fits();
        await shot(name + "-" + colorScheme + "-" + width);
      }
    }
  };
  await matrix("direct");
  await button("Done").click();
  await matrix("typed");
  assert.match(await page.getByTestId("source-summary").innerText(), /GPT/);
  assert.doesNotMatch(
    await page.locator(".readiness").innerText(),
    /OpenAI|Charges/,
  );
  await button("Live suggestions details").click();
  assert.match(
    await page.getByRole("tooltip").innerText(),
    /OpenAI receives typed questions.*Charges may apply/,
  );
  await page.keyboard.press("Escape");
  assert.equal(await agreement.count(), 0);
  await reviewWithdrawal();
  async function reviewWithdrawal() {
    await button("Settings").click();
    await review.click();
    await matrix("terms");
    await button("Withdraw acceptance").click();
    await review.and(page.locator(":focus")).waitFor();
    assert.equal(
      await page.evaluate(() => localStorage.termsVersion),
      undefined,
    );
    await button("Done").click();
    assert(await toggle.isDisabled());
    await matrix("terms-required");
    await accept();
    assert(await toggle.isEnabled());
  }
  await toggle.click();
  await page.getByText("Text only · No recording").waitFor();
  assert(
    await page.evaluate(
      () =>
        window.options.directConsent &&
        !window.options.gpt &&
        !window.options.translator &&
        window.options.provider === "direct" &&
        window.options.key === "mock-direct" &&
        !JSON.stringify(localStorage).includes("mock-direct"),
    ),
  );
  assert.equal(await page.getByRole("meter").count(), 0);
  await matrix("direct-empty");
  await page.evaluate(() => {
    window.frame.turns = [
      {
        turnId: "text",
        revision: 1,
        text: "What is a cache?",
        result: "GPT",
        language: "en",
        cards: [],
        suggestion: {
          answer: "A cache stores reusable results.",
          senior: "Caching reduces latency but risks stale results.",
          example: "Imagine a store caching its catalog.",
        },
      },
    ];
    window.frame.sequence++;
  });
  await page.getByText("GPT · EN").waitFor();
  await matrix("direct-answer");
  assert.equal(await headings.count(), 0);
  await page.evaluate(() => {
    Object.assign(window.frame.turns[0], {
      suggestion: null,
      result: "GPT refused",
    });
    window.frame.sequence++;
  });
  await page.getByText("GPT refused").waitFor();
  assert.equal(await page.locator(".reading article").count(), 0);
  await page.evaluate(() => {
    window.frame.turns[0] = {
      turnId: "text",
      revision: 2,
      text: "What is a cache?",
      result: "GPT timed out",
      cards: [],
    };
    window.frame.sequence++;
  });
  await page.getByText("GPT timed out").waitFor();
  assert.equal(await page.locator(".reading article").count(), 0);
  await toggle.click();
  await button("Review GPT access").click();
  assert(!(await allowDirect.isChecked()));
  await page.reload();
  await matrix("onboarding");
  await button("Set up speech").click();
  assert(
    !(await page.evaluate(() => window.commands.includes("install_speech"))),
  );
  await button("Download & set up").click();
  await page.getByText("50% downloaded").waitFor();
  await matrix("download");
  await button("Cancel").click();
  await page.getByText("Download cancelled").waitFor();
  await button("Retry download").click();
  await page.evaluate(() => window.damage());
  await page.getByText("Checksum mismatch").waitFor();
  await page.mouse.move(1, 1);
  await matrix("retry");
  await button("Retry download").click();
  await page.evaluate(() => window.complete());
  await page.getByText("Ready offline").waitFor();
  await page.reload();
  await button("Start session").waitFor();
  await matrix("prepared");
  await button("Settings").click();
  await expand("speech");
  await page.locator("#advanced summary").click();
  await selectPath("Change · Speech model", "/manual/other.bin");
  await button("Choose file · Pause detection").waitFor();
  await button("Use downloaded models").click();
  assert(await page.evaluate(() => !!sessionStorage.models));
  await button("Remove downloaded models").click();
  await button("Download & set up").waitFor();
  await page.reload();
  await button("Record without transcription").waitFor();
  await page.evaluate(() => (location.hash = "damaged"));
  await page.reload();
  await button("Set up speech").click();
  await page.getByText(/Speech files missing/).waitFor();
  await button("Retry download").waitFor();
  assert(
    !(await page.evaluate(() => window.commands.includes("install_speech"))),
  );
  await checkSettings({ page, button, expand, shot, fits, accept });
  // Typed practice uses only synthetic IPC, including the interruption.
  const reader = page.locator(".reading");
  const readOffset = () => reader.evaluate((el) => el.scrollTop);
  for (const width of [360, 440]) {
    await page.setViewportSize({ width, height: width === 360 ? 460 : 540 });
    for (const theme of ["light", "dark"])
      for (const font of [17, 32]) {
        const prefix = "matches-" + width + "-" + theme + "-" + font;
        await page.evaluate(
          ({ theme, font }) => {
            location.hash = "";
            localStorage.clear();
            localStorage.theme = theme;
            localStorage.font = String(font);
          },
          { theme, font },
        );
        await page.reload();
        await accept();
        if (font === 32) {
          await button("Settings").click();
          await expand("appearance");
          assert.match(await page.locator("#appearance").innerText(), /32 px/);
          await shot(prefix + "-settings");
          await button("Done").click();
        }
        await page.getByTestId("try").click();
        await page.getByText("Text only · No recording").waitFor();
        await page.locator(".ask button:enabled").waitFor();
        await question.fill("How do you keep reads fast?");
        await question.press("Enter");
        await checkMatch(2, 0);
        await question.press("ArrowRight");
        await question.press("2");
        await checkMatch(2, 0);
        await question.fill("");
        await page.evaluate(() => {
          const turn = window.frame.turns[0];
          turn.revision++;
          turn.text =
            window.lastQuestion +
            (localStorage.theme === "dark"
              ? " Suppose a product price changes just before checkout. How would you prevent a stale price from appearing on the final invoice?"
              : "");
          turn.cards[0].answer = "Cache frequent reads.";
          turn.cards.push({
            documentKey: "guide",
            blockKey: "ttl",
            senior:
              "Use a bounded lifetime. " +
              "Choose the limit based on the cost of stale reads. ".repeat(10),
            example: "Suppose a price changes during checkout.",
            tags: [],
            question:
              "How do you refresh cached data after a product price changes?",
            answer:
              "Expire old values. " +
              "Invalidate the entry after each write and check the price again at checkout. ".repeat(
                8,
              ),
          });
          window.frame.sequence++;
        });
        await checkMatch(3, 0);
        await page.mouse.move(1, 1);
        const tabs = await tabPositions();
        await fits();
        assert(
          await reader.evaluate(
            (el) =>
              el.querySelector("article").getBoundingClientRect().top <
              el.getBoundingClientRect().bottom,
          ),
        );
        if (theme === "light") assert.equal(await readOffset(), 0);
        assert.equal(await reader.locator(".source").count(), 0);
        assert.equal(
          await reader.getByText("Library", { exact: true }).count(),
          0,
        );
        await shot(prefix + "-first");
        await headings.last().press("Enter");
        await checkMatch(3, 2);
        await fits();
        assert(
          await headings
            .last()
            .evaluate(
              (el) =>
                el.matches(":focus-visible") &&
                Math.abs(
                  el.getBoundingClientRect().top -
                    el.closest(".reading").getBoundingClientRect().top,
                ) < 1,
            ),
        );
        assert.equal(await reader.locator(".source").count(), 0);
        assert.equal(
          await reader.getByText("Library", { exact: true }).count(),
          0,
        );
        await shot(prefix + "-third");
        const top = await readOffset();
        await page.keyboard.press("ArrowDown");
        await painted();
        const position = await readOffset();
        assert(position > top);
        await page.keyboard.press("2");
        assert.match(await visibleAnswer(), /bounded lifetime/);
        assert.equal(await readOffset(), top);
        assert(
          await reader.evaluate(
            (el) =>
              el.querySelector("article").getBoundingClientRect().top <
              el.getBoundingClientRect().bottom,
          ),
        );
        await checkShown(2, "senior", 2);
        await shot(prefix + "-senior");
        await page.keyboard.press("1");
        assert.equal(await readOffset(), position);
        await shot(prefix + "-reading");
        await page.evaluate(() => window.add(2));
        await button("New question").waitFor();
        assert.equal(await readOffset(), position);
        assert.deepEqual(await tabPositions(), tabs);
        assert(
          await headings.last().evaluate((el) => el === document.activeElement),
        );
        await shot(prefix + "-incoming");
        for (const control of [toggle, question]) {
          const box = await control.boundingBox();
          assert(
            box && box.y + box.height <= (await page.viewportSize()).height,
          );
        }
        await button("All Q&A").click();
        await button("Live").click();
        assert.equal(await readOffset(), position);
        await button("New question").click();
        await page.keyboard.press("Alt+ArrowUp");
        await checkMatch(3, 2);
        assert.equal(await readOffset(), position);
        await page.keyboard.press("ArrowLeft");
        await page.keyboard.press("ArrowRight");
        assert.equal(await readOffset(), top);
        // Inject a Russian Live snapshot with controlled local completions.
        const prefixRu = prefix + "-ru";
        await page.evaluate(() => {
          window.add(3);
          const turn = window.frame.turns.at(-1);
          turn.cards = structuredClone(turn.cards);
          turn.cards.push({
            ...turn.cards[0],
            documentKey: "another",
            question: "How do entries expire?",
          });
          turn.text = "Зачем нужен кэш?";
          turn.language = "ru";
          turn.translateAnswers = true;
          turn.cards[0].answer = "Store frequent reads.";
          turn.cards[1].answer = "Expire stale entries. ".repeat(24);
          window.shown = [];
          window.paintTimes = {};
          window.retrievedAt = performance.now();
          window.finishTranslation = (index, field, value) => {
            (turn.cards[index].translations ??= {})[field] = value;
            window.frame.sequence++;
          };
        });
        await button("New question").click();
        await page.getByText("Translating…").waitFor();
        await painted();
        assert.equal(await visibleAnswer(), "Store frequent reads.");
        assert.deepEqual(
          await page.evaluate(() =>
            window.shown
              .filter((e) => e.turnId === "3")
              .map((e) => [e.index, e.field, e.translated]),
          ),
          [[0, "answer", false]],
        );
        await page.mouse.move(1, 1);
        assert.equal(
          await reader.locator(".source small").first().innerText(),
          "Original",
        );
        await shot(prefixRu + "-first");
        await page.evaluate(() =>
          window.finishTranslation(0, "answer", "Сохраните частые ответы."),
        );
        await button("Show original").waitFor();
        await painted();
        assert.equal(await visibleAnswer(), "Сохраните частые ответы.");
        assert.equal(
          await page.evaluate(() => window.shown.at(-1).translated),
          true,
        );
        console.log(
          prefixRu,
          "mock ms after retrieval including navigation and screenshot",
          await page.evaluate(() => window.paintTimes),
        );
        await shot(prefixRu + "-translated");
        await headings.nth(1).click();
        await painted();
        await page.keyboard.press("ArrowLeft");
        assert.equal(await visibleAnswer(), "Сохраните частые ответы.");
        await page.keyboard.press("ArrowRight");
        await painted();
        await page.keyboard.press("ArrowDown");
        await painted();
        const reading = await readOffset();
        const before = await page.locator(".reading article").boundingBox();
        await page.evaluate(() =>
          window.finishTranslation(1, "answer", "Удалите старые записи."),
        );
        await button("Show translation").waitFor();
        assert.equal(await readOffset(), reading);
        assert.deepEqual(
          await page.locator(".reading article").boundingBox(),
          before,
        );
        assert.match(await visibleAnswer(), /Expire stale/);
        assert(
          await headings.nth(1).evaluate((el) => document.activeElement === el),
        );
        await shot(prefixRu + "-reading");
        await page.keyboard.press("ArrowUp");
        await painted();
        await shot(prefixRu + "-ready");
        await button("Show translation").click();
        assert.equal(await visibleAnswer(), "Удалите старые записи.");
        await button("Senior").click();
        await painted();
        assert.equal(
          await page.evaluate(() => window.shown.at(-1).field),
          "senior",
        );
        await page.evaluate(() =>
          window.finishTranslation(1, "senior", "Проверьте срок хранения."),
        );
        await button("Show translation").click();
        assert.equal(await visibleAnswer(), "Проверьте срок хранения.");
        await button("Simple").click();
        assert.equal(await visibleAnswer(), "Удалите старые записи.");
        await headings.last().click();
        await painted();
        await page.evaluate(() =>
          window.finishTranslation(2, "answer", { error: 1 }),
        );
        await page.getByText("Translation unavailable").waitFor();
        const retry = reader.getByRole("button", {
          name: "Retry",
          exact: true,
        });
        const errorBox = await reader.locator("article").boundingBox();
        assert.equal(
          await reader.getByText("Original", { exact: true }).count(),
          0,
        );
        assert.equal(
          await reader
            .locator(".translation-error")
            .evaluate((el) => getComputedStyle(el).fontSize),
          "13px",
        );
        assert.equal(
          await reader
            .locator("article")
            .evaluate((el) => getComputedStyle(el).fontSize),
          font + "px",
        );
        await page.mouse.move(1, 1);
        assert(
          await headings
            .last()
            .evaluate(
              (el) =>
                el.getBoundingClientRect().top -
                  el.closest(".reading").getBoundingClientRect().top <
                6,
            ),
        );
        await shot(prefixRu + "-error");
        await retry.click();
        await page.getByText("Translating…").waitFor();
        assert.deepEqual(
          await reader.locator("article").boundingBox(),
          errorBox,
        );
        assert.equal(await retry.count(), 0);
        await page.mouse.move(1, 1);
        await shot(prefixRu + "-retry");
        await page.evaluate(() =>
          window.finishTranslation(2, "answer", { error: 2 }),
        );
        await retry.waitFor();
        await retry.press("Enter");
        await page.getByText("Translating…").waitFor();
        await page.evaluate(() =>
          window.finishTranslation(2, "answer", "Сохраните данные."),
        );
        await button("Show translation").waitFor();
        assert.deepEqual(
          await reader.locator("article").boundingBox(),
          errorBox,
        );
        await button("Show translation").click();
        assert.equal(await visibleAnswer(), "Сохраните данные.");
        await page.mouse.move(1, 1);
        await shot(prefixRu + "-recovered");
        assert.deepEqual(
          await page.evaluate(() =>
            window.retries.map(
              ({ turnId, revision, index, documentKey, field, attempt }) => [
                turnId,
                revision,
                index,
                documentKey,
                field,
                attempt,
              ],
            ),
          ),
          [1, 2].map((n) => ["3", 1, 2, "another", "answer", n]),
        );
        await fits();
        await headings.first().click();
        assert.equal(await visibleAnswer(), "Сохраните частые ответы.");
        await headings.nth(1).click();
        assert.equal(await visibleAnswer(), "Удалите старые записи.");
        await page.keyboard.press("3");
        await painted();
        await page.evaluate(() => window.add(4));
        await button("New question").click();
        await page.evaluate(() =>
          window.finishTranslation(1, "example", "Поздний ответ"),
        );
        await page.getByText("Question 4", { exact: true }).waitFor();
        await painted();
        assert.doesNotMatch(await visibleAnswer(), /Поздний/);
        assert.deepEqual(await tabPositions(), tabs);
        await button("All Q&A").click();
        await page.evaluate(() => {
          window.add(5);
          const turn = window.frame.turns.at(-1);
          turn.cards = structuredClone(turn.cards);
          turn.language = "ru";
          turn.translateAnswers = true;
          window.frame.sequence++;
        });
        await page.waitForTimeout(180);
        assert(
          !(await page.evaluate(() =>
            window.shown.some((e) => e.turnId === "5"),
          )),
        );
        await button("Live ●").click();
        await page.getByText("Translating…").waitFor();
        await painted();
        await page.evaluate(() => {
          window.frame.turns.at(-1).cards[0].translations = {
            answer: "Первый показ",
          };
          window.frame.sequence++;
        });
        await button("Show original").waitFor();
        assert.equal(await visibleAnswer(), "Первый показ");
        await page.evaluate(() => {
          window.add(6);
          const turn = window.frame.turns.at(-1);
          turn.cards = structuredClone(turn.cards);
          turn.cards[0].answer = "Detailed explanation. ".repeat(80);
          turn.language = "ru";
          turn.translateAnswers = true;
          window.frame.sequence++;
        });
        await page.getByText("Question 6", { exact: true }).waitFor();
        await reader.focus();
        if (theme === "dark") {
          await page.keyboard.press("Tab");
          assert(
            await headings
              .first()
              .evaluate((el) => el === document.activeElement),
          );
        }
        await page.keyboard.press("PageDown");
        await button("Follow live").waitFor();
        await page.waitForTimeout(350);
        const scrolled = await readOffset();
        assert(scrolled > 0);
        await page.evaluate(() => {
          window.frame.turns.at(-1).cards[0].translations = {
            answer: "Не заменять",
          };
          window.frame.sequence++;
        });
        await button("Show translation").waitFor();
        assert.equal(await readOffset(), scrolled);
        assert.match(await visibleAnswer(), /Detailed explanation/);
        await page.keyboard.press("Home");
        await page.waitForFunction(
          () => document.querySelector(".reading").scrollTop === 0,
        );
        await button("Follow live").click();
        await page.evaluate(() => {
          window.add(7);
          const turn = window.frame.turns.at(-1);
          turn.cards = structuredClone(turn.cards);
          turn.language = "ru";
          turn.translateAnswers = true;
          window.frame.sequence++;
          window.delayStop = true;
        });
        await page.getByText("Translating…").waitFor();
        await painted();
        await toggle.click();
        await page.getByText("Stopped", { exact: true }).waitFor();
        await page.evaluate(() => {
          window.frame.turns.at(-1).cards[0].translations = {
            answer: "После Stop",
          };
          window.frame.sequence++;
        });
        await page.waitForTimeout(180);
        assert.doesNotMatch(await visibleAnswer(), /После Stop/);
        assert.equal(await button("Show translation").count(), 0);
        await page.evaluate(() => window.releaseStop());
        await button("Try without recording").waitFor();
      }
  }
  await page.evaluate(() => {
    location.hash = "";
    localStorage.clear();
    sessionStorage.models = JSON.stringify({
      model: "/mock/model.bin",
      silero: "/mock/vad.bin",
    });
  });
  await page.reload();
  await button("Settings").click();
  await expand("library");
  await choose("Library source", "Local JSON");
  await page.mouse.move(0, 0);
  await matrix("import-empty");
  await expand("suggestions");
  await page.locator("#suggestion-setup summary").first().press("Enter");
  await button("Download & enable").waitFor();
  assert.equal(await page.locator("#suggestion-setup").count(), 1);
  assert.equal(await page.getByTestId("save-key").count(), 0);
  assert.equal(
    await page.evaluate(
      () => window.commands.filter((c) => c === "suggestion_files").length,
    ),
    1,
  );
  await page.locator("#suggestion-setup summary").first().press("Space");
  await expand("library");
  assert.doesNotMatch(
    await page.locator("#library").innerText(),
    /not loaded|timing/i,
  );
  await upload(readFileSync("contracts/cards.json"));
  await page.getByRole("status").filter({ hasText: "cards" }).waitFor();
  const replacement = page.waitForEvent("filechooser");
  await button("Replace").click();
  await (await replacement).setFiles([]);
  await page.getByText("52 cards", { exact: true }).waitFor();
  await upload(readFileSync("contracts/cards.json"));
  await page.getByText("52 cards", { exact: true }).waitFor();
  await page.mouse.move(0, 0);
  await matrix("import-cards");
  await expand("suggestions");
  assert.match(await button("Answer timing").innerText(), /Automatic/);

  await button("Answer timing").focus();
  await page.keyboard.press("Enter");
  await page.getByRole("dialog").waitFor();
  await page.keyboard.press("Escape");
  await page.getByRole("dialog").waitFor({ state: "hidden" });
  const advancedPack = async () => {
    if (!(await page.locator("#suggestion-setup").evaluate((el) => el.open)))
      await page.locator("#suggestion-setup > summary").click();
    await page.locator("#suggestions").getByText("Advanced").click();
  };
  await advancedPack();
  await selectPath("Choose temporary folder", null, true);
  await selectPath("Choose temporary folder", "/mock/runtime", true);
  await selectPath("Change temporary folder", null, true);
  await page.getByText(/\/mock\/runtime/).waitFor();
  await page.mouse.move(0, 0);
  await button("Clear pack").evaluate((el) =>
    el.scrollIntoView({ block: "end" }),
  );
  await matrix("automatic-setup");
  await expand("assistance");
  await gpt.click();
  await page.getByLabel("OpenAI API key").fill("mock-timing");
  const translateToggle = page.getByRole("switch", {
    name: "Translate answers",
  });
  await translateToggle.click();
  await page.getByLabel("Local translation model").fill("mock-model");
  await expand("suggestions");
  await page
    .locator("#suggestions")
    .getByText(/Answer tools use completed/)
    .waitFor();
  await choose("Answer timing", "After speech");
  await button("Clear pack").waitFor();
  await choose("Answer timing", "Automatic");
  await expand("assistance");
  assert.equal(
    await page.getByLabel("OpenAI API key").inputValue(),
    "mock-timing",
  );
  assert.equal(
    await page.getByLabel("Local translation model").inputValue(),
    "mock-model",
  );
  await gpt.click();
  await translateToggle.click();
  await expand("suggestions");
  await page.getByText(/\/mock\/runtime/).waitFor();
  await page.setViewportSize({ width: 360, height: 460 });
  await button("Done").click();
  await accept();
  await choose("Interview language", "Русский");
  assert(await toggle.isEnabled());
  await button("Settings").click();
  await expand("suggestions");
  await page.getByText(/Choose English or Auto/).waitFor();
  await button("Done").click();
  await matrix("after-speech");
  await choose("Interview language", "English");
  assert.doesNotMatch(
    await page.locator(".readiness").innerText(),
    /during English|after speech/,
  );
  await matrix("automatic-ready");
  await button("Settings").click();
  await expand("suggestions");
  await choose("Answer timing", "After speech");
  await button("Done").click();
  await toggle.click();
  await page.getByLabel("Recording").waitFor();
  assert.equal(await page.evaluate(() => window.options.timing), "afterSpeech");
  assert.equal(await page.evaluate(() => window.options.earlyPack), "");
  await button("Settings").click();
  assert.equal(await section("library").count(), 0);
  await button("Done").click();
  await toggle.click();
  await button("Back to home").click();
  await button("Settings").click();
  await expand("library");
  await choose("Library source", "Sample library");
  await choose("Library source", "Local JSON");
  await upload(readFileSync("contracts/cards.json"));
  await page.getByRole("status").filter({ hasText: "cards" }).waitFor();
  await expand("suggestions");
  assert.match(await button("Answer timing").innerText(), /after speech/i);
  await choose("Answer timing", "Automatic");
  await advancedPack();
  await page.getByText(/\/mock\/runtime/).waitFor();
  assert(
    !(await page.evaluate(() =>
      JSON.stringify(localStorage).includes("/mock/runtime"),
    )),
  );
  await button("Done").click();
  await page.evaluate(() => {
    window.delayStart = true;
    window.rejectStart = true;
  });
  await toggle.click();
  await page.waitForFunction(() => window.releaseStart);
  assert(await page.locator(".workspace").evaluate((el) => el.inert));
  assert(await toggle.isDisabled());
  await page.evaluate(() => window.releaseStart());
  await page.getByRole("alert").waitFor();
  assert(!(await page.locator(".workspace").evaluate((el) => el.inert)));
  await page.evaluate(() => {
    window.delayStart = false;
    window.rejectStart = false;
    window.prepareEarly = true;
  });
  const backend = page.getByTestId("speech-backend");
  const earlyStatus = async (changes) =>
    page.evaluate((changes) => {
      Object.assign(window.frame, changes);
      window.frame.sequence++;
    }, changes);
  await toggle.click();
  await page.getByText("Preparing…").waitFor();
  await earlyStatus({ speechBackend: "CPU · GPU setup failed" });
  await backend.filter({ hasText: "GPU setup failed" }).waitFor();
  await page.mouse.move(0, 0);
  assert.equal(await page.locator(".reading").innerText(), "");
  await matrix("early-preparing");
  await toggle.click();
  await backend.waitFor({ state: "hidden" });
  await toggle.click();
  await page.getByText("Preparing…").waitFor();
  await earlyStatus({ status: "Failed", error: "Cannot initialize Whisper" });
  await page
    .getByRole("alert")
    .filter({ hasText: "Cannot initialize Whisper" })
    .waitFor();
  await toggle.click();
  await page.getByText("Preparing…").waitFor();
  await earlyStatus({ speechBackend: "Auto" });
  await backend.filter({ hasText: "Auto" }).waitFor();
  await page.setViewportSize({ width: 360, height: 460 });
  await page.evaluate(() => {
    window.frame.status = "Recording";
    window.add(1);
    window.shown = [];
    Object.defineProperty(document, "visibilityState", {
      configurable: true,
      value: "hidden",
    });
    window.frame.liveId = "1";
    window.frame.turns[0].text = "Long question ".repeat(100);
    window.frame.turns[0].cards.length = 1;
    const card = window.frame.turns[0].cards[0];
    card.answer = "Pinned answer. ".repeat(200);
    card.senior = "Pinned details. ".repeat(200);
    card.example = "Example answer.";
    window.frame.sequence++;
  });
  await page.locator("article").filter({ hasText: "Pinned answer" }).waitFor();
  await page.waitForTimeout(140);
  assert(!(await page.evaluate(() => window.shown.some((d) => d.following))));
  await page.evaluate(() => {
    delete document.visibilityState;
    document.dispatchEvent(new Event("visibilitychange"));
  });
  await page.waitForFunction(() =>
    window.shown.some((d) => d.following && d.firstLine),
  );
  const optionsEarly = await page.evaluate(() => window.options);
  assert(
    optionsEarly.timing === "automatic" &&
      !optionsEarly.gpt &&
      !optionsEarly.translator &&
      !optionsEarly.key,
  );
  assert.equal(optionsEarly.earlyPack, "/mock/runtime");
  assert.equal(optionsEarly.managedPack, false);
  await page.setViewportSize({ width: 360, height: 460 });
  const earlyReader = page.locator(".reading");
  assert.equal(await button("Follow live").count(), 0);
  await earlyReader.focus();
  const beforeArrow = await earlyReader.evaluate((e) => e.scrollTop);
  await page.keyboard.press("ArrowDown");
  await page.waitForTimeout(200);
  assert((await earlyReader.evaluate((e) => e.scrollTop)) > beforeArrow);
  await page.keyboard.press("PageDown");
  await button("Follow live").waitFor();
  await page.waitForTimeout(300);
  await button("Senior").click();
  await earlyReader.focus();
  const seniorStart = await earlyReader.evaluate((e) => e.scrollTop);
  await page.keyboard.press("PageDown");
  await page.waitForTimeout(300);
  const position = await earlyReader.evaluate((e) => e.scrollTop);
  assert(position > seniorStart);
  const readerBox = await earlyReader.boundingBox();
  await earlyStatus({ speechBackend: "CPU · Auto decode failed" });
  await backend.filter({ hasText: "CPU · Auto decode failed" }).waitFor();
  assert.deepEqual(await earlyReader.boundingBox(), readerBox);
  await earlyStatus({ earlyWarning: "Early search timed out." });
  await page.getByRole("alert").waitFor();
  await earlyStatus({ earlyWarning: null });
  await page.getByRole("alert").waitFor({ state: "hidden" });
  assert.match(await backend.innerText(), /CPU/);
  await page.evaluate(() => {
    window.frame.liveId = null;
    window.frame.sequence++;
  });
  await page.waitForTimeout(160);
  assert.equal(await earlyReader.evaluate((e) => e.scrollTop), position);
  assert(await toggle.isEnabled());
  assert.match(await earlyReader.innerText(), /Pinned details/);
  await page.evaluate(() => {
    window.add(2);
    window.frame.liveId = "2";
  });
  await button("New question").waitFor();
  assert.equal(await earlyReader.evaluate((e) => e.scrollTop), position);
  await fits();
  await page.mouse.move(0, 0);
  await matrix("early-held");
  assert.match(await earlyReader.innerText(), /Pinned details/);
  assert.match(await backend.innerText(), /CPU/);
  assert(await toggle.isEnabled());
  await button("New question").click();
  await page.getByText("Question 2", { exact: true }).waitFor();
  await page.evaluate(() => {
    window.frame.liveId = null;
    window.frame.sequence++;
  });
  await page.getByText("Listening…", { exact: true }).waitFor();
  await page.keyboard.press("Alt+ArrowUp");
  await page.getByText("Question 2", { exact: true }).waitFor();
  await button("Follow live").click();
  await page.getByText("Listening…", { exact: true }).waitFor();
  // Pin after a new publication commits, before the second paint frame.
  await page.evaluate(() => {
    const reader = document.querySelector(".reading");
    const observer = new MutationObserver(() => {
      if (!reader.textContent.includes("Question 3")) return;
      observer.disconnect();
      requestAnimationFrame(() =>
        reader.dispatchEvent(
          new PointerEvent("pointerdown", { bubbles: true }),
        ),
      );
    });
    observer.observe(reader, {
      subtree: true,
      childList: true,
      characterData: true,
    });
    window.add(3);
    window.frame.turns.at(-1).cards.length = 1;
    window.frame.liveId = "3";
  });
  await button("Follow live").waitFor();
  await page.waitForTimeout(150);
  assert(
    !(await page.evaluate(() =>
      window.shown.some((d) => d.turnId === "3" && d.following),
    )),
  );
  await page.evaluate(() => {
    window.add(4);
    window.frame.liveId = "4";
  });
  await button("New question").waitFor();
  await button("New question").click();
  await page.getByText("Question 4", { exact: true }).waitFor();
  assert.match(await backend.innerText(), /CPU/);
  await page.evaluate(() => {
    window.frame.turns.forEach((t) => (t.prefix = true));
    delete window.frame.liveId;
    window.frame.timingNotice =
      "Showing answers after speech. Offline pack unavailable. Using local text search.";
    window.frame.sequence++;
  });
  await page.getByText("Listening…", { exact: true }).waitFor();
  await page
    .getByRole("alert")
    .filter({ hasText: "local text search" })
    .waitFor();
  await page.evaluate(() => window.add(5));
  await page.getByText("Question 5", { exact: true }).waitFor();
  await page.waitForFunction(() =>
    window.shown.some((d) => d.turnId === "5" && d.following === undefined),
  );
  assert(await toggle.isEnabled());
  await matrix("local-recovery");
  await toggle.click();
  await button("Back to home").click();
  await choose("Audio input", /Demo/);
  await toggle.click();
  await page.getByLabel("Recording").waitFor();
  assert.equal(await page.evaluate(() => window.options.earlyPack), "");
  await toggle.click();
  await button("Back to home").waitFor();
  await page.evaluate(() => (location.hash = "#unsupported"));
  await page.reload();
  await button("Settings").click();
  await expand("library");
  await choose("Library source", "Local JSON");
  await upload(readFileSync("contracts/cards.json"));
  await button("Replace").waitFor();
  await expand("suggestions");
  await page.getByText(/Apple silicon/).waitFor();
  assert.equal(await button("Answer timing").count(), 0);
  assert.equal(await button("Choose temporary folder").count(), 0);
  await button("Done").click();
  assert.doesNotMatch(
    await page.locator(".readiness").innerText(),
    /after speech/,
  );
  await toggle.click();
  await page.getByLabel("Recording").waitFor();
  assert.equal(await page.evaluate(() => window.options.earlyPack), "");
  await toggle.click();
  await button("Back to home").waitFor();
  assert(
    !(await page.evaluate(() => window.commands.includes("suggestion_files"))),
  );
  await page.evaluate(() => {
    location.hash = "";
    localStorage.language = "en";
    localStorage.topic = "";
  });
  await page.reload();
  const localSetup = async () => {
    await button("Settings").click();
    await expand("library");
    await choose("Library source", "Local JSON");
    await button("Done").click();
    await button("Import cards").click();
    await page.locator("#import-cards:focus").waitFor();
    await upload(readFileSync("contracts/cards.json"));
    await button("Replace").waitFor();
  };
  await localSetup();
  await button("Done").click();
  await choose("Company, role or topic", /micro1/i);
  await manageSources();
  const original = JSON.parse(readFileSync("contracts/cards.json"))[0];
  const invalidFiles = [
    "bad",
    "[]",
    JSON.stringify([original, original]),
    "unreadable",
  ];
  await page.evaluate(() => {
    const read = File.prototype.text;
    File.prototype.text = function () {
      if (this.name === "unreadable.json")
        return Promise.reject(new DOMException("Test read failure"));
      return read.call(this);
    };
  });
  for (const data of invalidFiles) {
    await upload(data);
    const alert = page
      .getByRole("alert")
      .filter({ hasText: "Current cards kept" });
    await alert.waitFor();
    await page.getByText("52 cards", { exact: true }).waitFor();
    if (data === "unreadable") {
      assert.match(await alert.innerText(), /Could not read/);
      await page.mouse.move(0, 0);
      await matrix("replace-error");
    }
    await alert.click();
    await button("Done").click();
    assert(await toggle.isEnabled());
    assert.match(await button("Company, role or topic").innerText(), /micro1/i);
    await button("All Q&A").click();
    assert.equal(
      await page.getByTestId("library").locator("details").count(),
      1,
    );
    await page.getByTestId("library").getByText("What is a cache?").waitFor();
    await button("Live").click();
    await manageSources();
  }
  await button("Done").click();
  await choose("Company, role or topic", /All topics/);
  await button("Settings").click();
  await expand("suggestions");
  const setupPack = page.locator("#suggestion-setup");
  await setupPack.locator(":scope > summary").click();
  assert.match(await setupPack.innerText(), /215.4 MB.*Hugging Face.*npm/);
  await page.mouse.move(0, 0);
  await matrix("download-offer");
  assert(
    !(await page.evaluate(() =>
      window.commands.includes("install_suggestions"),
    )),
  );
  await button("Download & enable").click();
  await page.getByText("46% downloaded").waitFor();
  assert(await button("Done").isDisabled());
  assert(await section("library").isDisabled());
  await page.keyboard.press("Control+2");
  await page.keyboard.press("Escape");
  await button("Cancel").waitFor();
  assert(
    await button("Cancel").evaluate((el) => el === document.activeElement),
  );
  await page.mouse.move(0, 0);
  await matrix("download-progress");
  await button("Cancel").click();
  await page.getByText("Download cancelled").waitFor();
  await page.locator("#suggestion-setup button:focus").waitFor();
  await page.keyboard.press("Enter");
  await page.evaluate(() => window.damagePack());
  await page.getByText("Verification failed").waitFor();
  await button("Retry download").click();
  await page.evaluate(() => window.completePack());
  await button("Remove suggestion files").waitFor();
  await matrix("download-installed");
  await button("Done").click();
  assert.equal(await button("Live").getAttribute("aria-pressed"), "true");
  await toggle.click();
  await page.getByLabel("Recording").waitFor();
  assert.equal(
    await page.evaluate(() => window.options.earlyPack),
    "/temporary/managed",
  );
  assert(await page.evaluate(() => window.options.managedPack));
  await toggle.click();
  await button("Back to home").waitFor();
  await page.reload();
  await button("Settings").click();
  await expand("speech");
  await button("Remove suggestion files").waitFor();
  assert.equal(await section("suggestions").count(), 0);
  await page.mouse.move(0, 0);
  await matrix("cold-cleanup");
  await page.evaluate(() => (window.removalFailure = true));
  await button("Remove suggestion files").click();
  await page.getByText(/Removal incomplete/).waitFor();
  await page.evaluate(() => (window.removalFailure = false));
  await button("Remove suggestion files").click();
  await button("Remove suggestion files").waitFor({ state: "hidden" });
  await page.evaluate(
    () => (sessionStorage.suggestions = "/temporary/managed"),
  );
  await page.reload();
  await page.evaluate(() => (window.delayPack = true));
  await localSetup();
  await expand("suggestions");
  await setupPack.locator(":scope > summary").click();
  await page.getByText("Checking local files…").waitFor();
  await setupPack.getByText("Advanced").click();
  await setupPack.getByText("Open models folder").click();
  assert(await page.evaluate(() => window.commands.includes("open_models")));
  await selectPath("Choose temporary folder", "/mock/new", true);
  await page.evaluate(() => window.restorePack());
  await button("Remove suggestion files").waitFor();
  await setupPack.getByText("/mock/new").waitFor();
  await button("Clear pack").click();
  await setupPack.getByText(/Files checked again at Start/).waitFor();
  assert(
    !(await page.evaluate(() =>
      window.commands.includes("install_suggestions"),
    )),
  );
  await choose("Answer timing", "After speech");
  await page.evaluate(() => (window.badPointer = true));
  await button("Remove suggestion files").click();
  await page.getByText(/files untouched/).waitFor();
  await button("Forget suggestion setup").click();
  await button("Remove suggestion files").waitFor({ state: "hidden" });
  await button("Done").click();
  assert(await toggle.isEnabled());
  await manageSources();
  await choose("Library source", "Memora · search");
  for (const host of ["mock", "reject"]) {
    await page.locator("[name=origin]").fill("https://" + host + ".invalid");
    await page.locator("[name=password]").fill("mock-password");
    await page.locator("[name=token]").fill("mock-token");
    await button("Load library").click();
    if (host === "mock")
      await page.getByText("52 cards", { exact: true }).waitFor();
    else await page.getByText("Could not load library").waitFor();
  }
  await button("Done").click();
  assert(await toggle.isDisabled());
  await button("All Q&A").click();
  assert.equal(await page.getByTestId("library").locator("details").count(), 0);
  const fractional = await browser.newPage({
    viewport: { width: 360, height: 460 },
    deviceScaleFactor: 1.5,
  });
  await fractional.addInitScript(
    () =>
      (window.__TAURI_INTERNALS__ = {
        invoke: async (cmd) =>
          cmd === "init" ? { speech: true, cards: [], root: "" } : null,
      }),
  );
  await fractional.addInitScript(() =>
    Object.defineProperty(window, "localStorage", {
      get() {
        throw new Error("blocked");
      },
    }),
  );
  await fractional.goto(server.resolvedUrls.local[0]);
  await fractional.getByTestId("try").waitFor();
  assert.equal(
    await fractional
      .locator("nav > button")
      .first()
      .evaluate((el) => getComputedStyle(el).boxShadow),
    "none",
  );
  assert(await fractional.getByTestId("try").isDisabled());
  await fractional.getByLabel("Accept Terms of Use").click();
  await fractional.getByText(/Storage unavailable/).waitFor();
  assert(await fractional.getByTestId("try").isEnabled());
  await fractional.reload();
  await fractional.getByLabel("Accept Terms of Use").waitFor();
  await fractional.screenshot({ path: ".local/fractional.png" });
  await fractional.close();
  assert.deepEqual(errors, []);
  console.log(
    "Mock IPC UI passed: pin, history, library, stale event, saved, disk failure, recovery after reload",
  );
} finally {
  await browser.close();
  await server.close();
}
