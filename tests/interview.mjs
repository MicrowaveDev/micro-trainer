import { checkKnowledgeFolder } from "./knowledge.mjs";
import { checkLuna } from "./luna.mjs";
import { chromium } from "playwright";
import { preview } from "vite";
import assert from "node:assert/strict";
import { mkdirSync, readFileSync } from "node:fs";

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
        ({ a, b, bad, sample }) => {
          if (sessionStorage.unreadable) {
            const read = Storage.prototype.getItem;
            Storage.prototype.getItem = function (key) {
              if (key === "cardSelection") throw Error("Storage unavailable");
              return read.call(this, key);
            };
          }
          const folder = (window.folder = JSON.parse(
            sessionStorage.saved ?? "null",
          ) ?? {
            label: "Preparations",
            keys: [a, b, bad],
            saved: false,
            stale: false,
          });
          const catalog = () => ({
            entries: folder.keys.map((key) => ({
              key,
              token: key + (window.changed && key === a ? "-edited" : "-grant"),
              tags: key.endsWith("no-tags")
                ? ["interview:" + key]
                : [
                    "company:" +
                      (key === a || key.includes("example")
                        ? "example"
                        : "second"),
                    "role:test",
                    "interview:" + key,
                    "topic:cache",
                    ...(window.changed && key === a ? ["topic:edited"] : []),
                    ...(key === bad ? ["company:foo", "role:foo", "foo"] : []),
                  ],
            })),
            skipped: 0,
            limited: false,
          });
          window.starts = [];
          window.knowledgeActions = [];
          window.loads = 0;
          window.refreshes = 0;
          let revision = 0;
          const read = (refresh = false) => {
            const previous = JSON.stringify(folder.cards);
            if (folder.selected) {
              const company = folder.selected === a ? "example" : "second";
              folder.cards = Array.from(
                { length: sessionStorage.first ? 29 : window.single ? 1 : 2 },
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
            if (window.insert && folder.cards) {
              folder.cards.unshift({
                ...folder.cards[0],
                question: "Question inserted",
                answer: "Unrelated",
              });
              folder.cards.forEach(
                (card, i) => (card.blockKey = "q0" + (i + 1)),
              );
            }
            folder.stale = !!window.invalid;
            folder.error = folder.stale
              ? "Unsupported interview format. Check questions."
              : null;
            if (
              !window.granted ||
              !refresh ||
              folder.stale ||
              previous !== JSON.stringify(folder.cards)
            )
              folder.revision = String(++revision);
            return { ...structuredClone(folder), catalog: catalog() };
          };
          window.__TAURI_INTERNALS__ = {
            invoke: async (cmd, args) => {
              switch (cmd) {
                case "init":
                  window.granted = JSON.parse(
                    sessionStorage.approval ?? "null",
                  );
                  if (sessionStorage.holdRestore)
                    await new Promise(
                      (resolve) => (window.releaseRestore = resolve),
                    );
                  return {
                    cards: sessionStorage.fullSample
                      ? sample
                      : [
                          {
                            question: "Sample",
                            answer: "Practice",
                            documentKey: "guide",
                            blockKey: "1",
                            tags: ["practice"],
                          },
                        ],
                    folderSupported: true,
                    root: "/mock/archive",
                    speech: true,
                    earlyAvailable: true,
                    lunaKey: {
                      source: sessionStorage.source ?? "runtime",
                      available:
                        sessionStorage.source === "keychain"
                          ? null
                          : sessionStorage.source !== "none",
                      runtime: sessionStorage.source === "none",
                    },
                    folder: folder.saved ? read() : null,
                    knowledge: sessionStorage.pack
                      ? {
                          ...JSON.parse(sessionStorage.pack),
                          permission: sessionStorage.approval
                            ? {
                                ...JSON.parse(sessionStorage.approval),
                                revision: folder.revision,
                                token: "fresh-token",
                              }
                            : undefined,
                        }
                      : null,
                  };
                case "recover":
                  if (args.root !== "/mock/archive")
                    throw Error("Wrong archive");
                  return [];
                case "speech_files":
                  if (sessionStorage.first) return null;
                  return { model: "/mock/model", silero: "/mock/vad" };
                case "suggestion_files":
                  if (sessionStorage.holdPack)
                    await new Promise(
                      (resolve) => (window.releasePack = resolve),
                    );
                  if (sessionStorage.damaged) throw "Invalid E5 files";
                  if (sessionStorage.noPack) return null;
                  return "/mock/pack";
                case "choose_path":
                  return "/mock/pack";
                case "interview_folder": {
                  const r = args.request;
                  if (r.action === "discover") return !!window.standard;
                  if (r.action === "standard") {
                    if (!window.standard || Object.keys(r).length !== 1)
                      throw "Invalid standard request";
                    folder.connected = true;
                    folder.saveOnSelection = true;
                    folder.label = "interviews";
                  }
                  if (r.action === "catalog") {
                    if (window.holdCatalog)
                      await new Promise(
                        (resolve) =>
                          (window.releaseCatalog = () => {
                            window.holdCatalog = false;
                            resolve();
                          }),
                      );
                    return catalog();
                  }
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
                    window.selections = (window.selections ?? 0) + 1;
                    if (r.token !== r.key + "-grant") throw "Invalid selection";
                    if (r.key === bad) throw "Unsupported interview format.";
                    folder.selected = r.key;
                    folder.topic = r.tag;
                    if (folder.saveOnSelection) folder.saved = true;
                    folder.saveOnSelection = false;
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
                      topic: folder.topic,
                      keys: folder.keys,
                      label: folder.label,
                      connected: true,
                    });
                  else delete sessionStorage.saved;
                  if (r.action === "refresh") window.refreshes++;
                  if (window.delay && r.action === "refresh")
                    await new Promise((resolve) => (window.release = resolve));
                  return read(r.action === "refresh");
                }
                case "knowledge": {
                  const r = args.request;
                  window.knowledgeActions.push(r.action);
                  if (
                    window.failGrant &&
                    ["enable", "adopt"].includes(r.action)
                  )
                    throw "Check app storage and retry.";
                  const old =
                    window.filePack ??
                    JSON.parse(sessionStorage.pack ?? '{"name":"","count":0}');
                  const save = (pack) => {
                    sessionStorage.pack = JSON.stringify(pack);
                    return pack;
                  };
                  if (r.action === "status")
                    return { ...old, scoped: !!sessionStorage.approval };
                  if (r.action === "revoke") {
                    delete sessionStorage.approval;
                    return null;
                  }
                  if (
                    (r.action === "remove" || r.action === "disable") &&
                    window.failDisconnect
                  )
                    throw "Check app storage. Saved Knowledge sharing may resume after restart. Retry disconnecting.";
                  if (r.action === "chooseFolder" || r.action === "choose") {
                    assertPicker(r);
                    if (window.packResult === "cancel") return null;
                    if (window.packResult === "bad") throw "Invalid pack";
                  }
                  function assertPicker(request) {
                    if (Object.keys(request).length !== 1)
                      throw "Unexpected picker input";
                  }
                  delete sessionStorage.approval;
                  const off = { policy: "off", name: "", count: 0 };
                  if (r.action === "remove") {
                    delete window.filePack;
                    return save(off);
                  }
                  if (r.action === "chooseFolder") {
                    delete window.filePack;
                    return save({
                      name: "Reviewed facts",
                      folder: true,
                      count: 3,
                      revision: String(++revision),
                      policy: old.policy,
                    });
                  }
                  if (r.action === "choose") {
                    save(off);
                    return (window.filePack = {
                      name: window.packResult ?? "Lantern Library",
                      count: 2,
                      revision: String(++revision),
                      policy: old.policy,
                    });
                  }
                  if (r.action === "adopt" && old.policy === "off")
                    throw Error("Unexpected adoption");
                  if (!["disable", "adopt", "enable"].includes(r.action))
                    throw Error("Unknown action");
                  const next = {
                    ...old,
                    policy: r.action === "disable" ? "off" : "automatic",
                    error: undefined,
                  };
                  if (window.filePack) return (window.filePack = next);
                  return save(next);
                }
                case "luna_file":
                  if (window.cancelKey) return null;
                  if (window.invalidKey) throw Error("Invalid key file");
                  sessionStorage.source = "file";
                  return { source: "file", available: true };
                case "luna_key": {
                  const { action, value } = args;
                  if (action === "check" || action === "retry") {
                    window[action] = (window[action] ?? 0) + 1;
                    if (sessionStorage.holdKey)
                      await new Promise(
                        (resolve) => (window.releaseKey = resolve),
                      );
                    if (sessionStorage.disconnect) throw "Unavailable";
                    return {
                      source: "keychain",
                      available: !sessionStorage.locked,
                    };
                  }
                  if (action === "save" && !value?.startsWith("sk-synthetic-"))
                    throw "Invalid API key";
                  if (window.invalidKey) throw "Keychain unavailable";
                  if (action === "remove" && window.failPreference) {
                    sessionStorage.locked = "1";
                    throw "keyRemovedPreferenceFailed";
                  }
                  if (action === "save") window.saves = (window.saves ?? 0) + 1;
                  const source =
                    action === "remove"
                      ? "none"
                      : action === "runtime"
                        ? "runtime"
                        : "keychain";
                  sessionStorage.source = source;
                  return {
                    source,
                    available: source !== "none",
                    runtime: source === "none",
                  };
                }
                case "start": {
                  if (window.expired === "key" && args.options.knowledge) {
                    delete sessionStorage.approval;
                    throw "AI-assisted key unavailable. Retry or choose Local.";
                  }
                  if (window.expired && args.options.knowledge)
                    throw "Knowledge settings changed. Review Suggestions.";
                  if (window.badPack && args.options.automaticKnowledge) {
                    sessionStorage.pack = JSON.stringify({
                      ...JSON.parse(sessionStorage.pack),
                      count: 0,
                      error:
                        "Duplicate fact IDs. Give each fact a unique ID and reconnect.",
                    });
                  }
                  window.starts.push(args.options);
                  window.frame = {
                    status:
                      args.options.mode === "typed" ? "Typing" : "Recording",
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
                  if (window.preparing) return null;
                  window.lastSnapshot = window.frame.sequence;
                  return structuredClone(window.frame);
                case "control":
                  if (["shown", "generatedShown"].includes(args.action))
                    (window.paints ??= []).push(args);
                  if (args.action === "ask") window.asked = args.data;
                  if (args.action === "stop") {
                    window.frame.status = "Idle";
                    window.frame.turns = [];
                    window.frame.sequence++;
                  }
                  return;
                case "load":
                  window.loads++;
                  return {
                    id: args.import ? "json-id" : "memora-id",
                    search: !!args.token,
                    cards: [
                      {
                        question: "Other",
                        answer: "Other",
                        tags: ["company:example"],
                        documentKey: "other",
                        blockKey: "1",
                      },
                    ],
                  };
                default:
                  throw Error("Unexpected IPC " + cmd);
              }
            },
          };
        },
        {
          a,
          b,
          bad,
          sample: JSON.parse(readFileSync("contracts/cards.json", "utf8")),
        },
      );
      const button = (name) => page.getByRole("button", { name, exact: true });
      const shot = async (name) => {
        await page.mouse.move(1, 1);
        await page.evaluate(() => document.fonts.ready);
        await page.screenshot({
          animations: "disabled",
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
      const source = async () => {
        await button("Settings").click();
        await page.getByTestId("section-library").click();
      };
      const toggle = page.getByTestId("toggle");
      const refreshes = () => page.evaluate(() => window.refreshes);
      const refocus = () =>
        page.evaluate(() => {
          window.dispatchEvent(new Event("blur"));
          window.dispatchEvent(new Event("focus"));
        });
      const expectNoRefresh = async () => {
        const before = await refreshes();
        await refocus();
        assert.equal(await refreshes(), before);
      };
      const holdRefresh = async () => {
        await page.evaluate(() => {
          window.delay = true;
          delete window.release;
        });
        await refocus();
        await page.waitForFunction(() => !!window.release);
      };
      const releaseRefresh = () =>
        page.evaluate(() => {
          window.delay = false;
          window.release();
        });
      await page.goto(url);
      // First launch without models. Connect while browsing Sample.
      await page.evaluate(() => {
        sessionStorage.first = "yes";
        sessionStorage.fullSample = "yes";
      });
      await page.reload();
      const topic = button("Company, role or topic");
      const find = page.getByLabel("Find topic");
      const standard = button("Use ~/MicroTrainer/interviews");
      await page.evaluate(() => (window.standard = true));
      await topic.click();
      await standard.waitFor();
      assert(
        await standard.evaluate((el) => {
          const r = el.getBoundingClientRect();
          return (
            r.top >= 0 &&
            r.bottom <= innerHeight &&
            el.contains(
              document.elementFromPoint(r.left + r.width / 2, r.bottom - 1),
            )
          );
        }),
      );
      await shot("standard");
      await page.evaluate(() => delete sessionStorage.fullSample);
      await standard.click();
      await find.fill("2026-03-03");
      await page.getByTestId("available-topic").click();
      await topic.filter({ hasText: "Example" }).waitFor();
      assert.equal(await page.evaluate(() => window.folder.saved), true);
      await page.evaluate(() => {
        const saved = JSON.parse(sessionStorage.saved);
        saved.topic = "role:test";
        sessionStorage.saved = JSON.stringify(saved);
      });
      await page.reload();
      await topic.filter({ hasText: "Test" }).waitFor();
      await page.evaluate(() => {
        const saved = JSON.parse(sessionStorage.saved);
        saved.topic = "topic:removed";
        sessionStorage.saved = JSON.stringify(saved);
      });
      await page.reload();
      await topic.filter({ hasText: "Example" }).waitFor();
      assert.equal(await page.evaluate(() => window.granted), null);
      await source();
      await button("Disconnect").click();
      await done();
      await page.reload();
      await page.evaluate(() => (window.standard = true));
      await topic.click();
      await page.evaluate(() => (window.folder.keys = []));
      await standard.click();
      await page.getByText(/No preparations found/).waitFor();
      await page.keyboard.press("Escape");
      await page.evaluate((key) => window.folder.keys.push(key), a);
      await topic.click();
      await page.getByTestId("available-topic").first().waitFor();
      await page.keyboard.press("Escape");
      await page.reload();
      await page
        .getByTestId("source-summary")
        .filter({ hasText: "Sample library" })
        .waitFor();
      assert.equal(await page.evaluate(() => sessionStorage.saved), undefined);
      await button("All Q&A").click();
      await topic.click();
      await shot("connect");
      await page.keyboard.press("ArrowUp");
      await page
        .locator("dialog .connect:focus")
        .filter({ hasText: "Manage answer sources…" })
        .waitFor();
      await page.keyboard.press("Enter");
      await page.locator("#library .pick:focus").waitFor();
      assert.equal(await page.locator("dialog[open]").count(), 0);
      await page.keyboard.press("Escape");
      await page.locator(".pick.tag:focus").waitFor();
      assert.equal(
        await button("All Q&A").getAttribute("aria-pressed"),
        "true",
      );
      await topic.click();
      const grant = button("Connect interview folder");
      await grant.click();
      await grant.waitFor();
      assert.equal(
        await page.evaluate(() => window.folder.connected),
        undefined,
      );
      await page.evaluate(() => (window.confirmFolder = true));
      await grant.click();
      await find.fill("example");
      const available = page.getByTestId("available-topic");
      await available.first().waitFor();
      assert.equal(await available.count(), 1);
      await find.fill("foo");
      assert.equal(await available.count(), 1);
      assert.match(await available.innerText(), /2026-03-01/);
      await find.fill("test");
      assert.equal(await available.count(), 3);
      await find.fill("cache");
      assert.equal(await available.count(), 3);
      await page.keyboard.press("Escape");
      assert(await topic.evaluate((el) => el === document.activeElement));
      const extra = "2026-03-03-example-" + "platform".repeat(12);
      await page.evaluate((key) => {
        window.folder.keys.unshift(key, "2026-03-04-no-tags");
        window.holdCatalog = true;
      }, extra);
      await topic.click();
      await find.fill("example");
      await page.keyboard.press("ArrowDown");
      await page.evaluate(() => window.releaseCatalog());
      await available.nth(1).waitFor();
      assert.equal(await available.count(), 2);
      assert.match(await available.nth(1).innerText(), /practice/);
      assert.equal(await find.inputValue(), "example");
      assert.match(
        await page.locator(":focus").getAttribute("aria-label"),
        /2026-03-03 · Test/,
      );
      await shot("collisions");
      assert(
        await page
          .locator("dialog[open] .options")
          .evaluate((el) => el.scrollWidth <= el.clientWidth + 1),
      );
      await page.keyboard.press("Enter");
      const library = page.getByTestId("library");
      await library.getByText("Question example 28", { exact: true }).waitFor();
      assert.equal(await library.locator("details").count(), 29);
      assert(!(await page.locator("main").innerText()).includes(a));
      await shot("all-29");
      const search = page.getByLabel("Search questions and answers");
      await search.fill("Question");
      const reading = library.getByText("Question example 15", { exact: true });
      await reading.click();
      await search.focus();
      const top = () =>
        reading.evaluate((el) => el.getBoundingClientRect().top);
      const before = await top();
      await holdRefresh();
      await refocus();
      await refocus();
      assert.equal(await refreshes(), 1);
      await page.evaluate(() => (window.insert = true));
      await releaseRefresh();
      await library.getByText("Question inserted").waitFor();
      assert.equal(await refreshes(), 2);
      assert.equal(await search.inputValue(), "Question");
      assert(await search.evaluate((el) => el === document.activeElement));
      assert.match(
        await library.locator("details[open]").innerText(),
        /Answer 15/,
      );
      assert(Math.abs((await top()) - before) <= 1);
      await page.evaluate(() => (window.insert = false));
      await refocus();
      await library
        .getByText("Question inserted")
        .waitFor({ state: "detached" });
      assert.match(
        await library.locator("details[open]").innerText(),
        /Answer 15/,
      );
      await button("Live").click();
      await topic.click();
      await find.fill("example");
      await page
        .getByTestId("active-topic")
        .filter({ hasText: "Example" })
        .waitFor();
      assert.equal(await page.getByTestId("active-topic").count(), 1);
      await shot("verified");
      assert.match(await page.getByTestId("active-topic").innerText(), /29/);
      await page.keyboard.press("Escape");
      await page.evaluate(() => (window.changed = true));
      await topic.click();
      await page.getByText(/Interview metadata changed/).waitFor();
      await page.keyboard.press("Escape");
      assert.match(await topic.innerText(), /Example/);
      await page.evaluate(() => (window.changed = false));
      await page.getByLabel("Accept Terms of Use").click();
      await toggle.click();
      await button("Stop").waitFor();
      assert.equal(await topic.count(), 0);
      assert.equal(
        await page.evaluate(() => window.starts[0].tag),
        "company:example",
      );
      await toggle.click();
      await topic.waitFor();
      await holdRefresh();
      await pick("Company, role or topic", "Use Sample");
      await releaseRefresh();
      await page
        .getByTestId("source-summary")
        .filter({ hasText: "Sample library" })
        .waitFor();
      await expectNoRefresh();
      await topic.click();
      await find.fill("no tags");
      assert.match(await available.innerText(), /No tags/);
      await find.fill("role:test");
      await available.filter({ hasText: "2026-03-01" }).click();
      await page.getByText("Unsupported interview format.").waitFor();
      assert.match(
        await page.getByTestId("source-summary").innerText(),
        /Sample/,
      );
      assert.equal(await page.evaluate(() => window.loads), 0);
      assert.equal(await page.evaluate(() => localStorage.topic), undefined);
      await page.evaluate(() => {
        delete sessionStorage.first;
        localStorage.clear();
      });
      await page.reload();

      await source();
      await pick("Library source", "Interview folder");
      await shot("first");
      await page.evaluate(() => (window.standard = true));
      await button("Find interviews").click();
      await standard.waitFor();
      await page.keyboard.press("Escape");
      await source();
      const connect = button("Choose interview folder");
      await connect.click();
      await connect.waitFor();
      await page.evaluate(() => (window.confirmFolder = true));
      await connect.click();
      await done();
      await expectNoRefresh();
      for (const view of ["Live", "All Q&A"]) {
        await button(view).click();
        await button("Select interview").click();
        await page.locator("dialog input:focus").waitFor();
        await page.keyboard.press("Escape");
        await page.locator(".pick.tag:focus").waitFor();
      }
      await button("Live").click();
      await source();
      assert.equal(await button("Interview").count(), 0);
      await page.getByText(/3 interviews available/).waitFor();
      await button("Find interviews").click();
      await find.fill("cache");
      await shot("picker");
      await page.keyboard.press("ArrowDown");
      await page.keyboard.press("Enter");
      await topic.filter({ hasText: "Example" }).waitFor();
      await source();
      assert.equal(await button("Reload").count(), 0);
      assert.equal(await button("Find interviews").count(), 0);
      assert(!(await page.locator("#interview").innerText()).includes(a));
      await shot("selected");
      await page.getByRole("switch", { name: "Reopen on launch" }).click();
      await done();
      const tag = button("Company, role or topic");
      assert.match(await tag.innerText(), /Example/);
      for (const view of ["All Q&A", "Live"]) {
        await button(view).click();
        assert.equal(await page.locator("nav .utilities button").count(), 1);
        assert.equal(await page.locator("nav .utilities").innerText(), "");
        await shot(view === "Live" ? "idle-live" : "idle-library");
        await pick("Company, role or topic", "Manage answer sources…");
        await page.locator("#library .pick:focus").waitFor();
        await done();
        await page.locator(".pick.tag:focus").waitFor();
        assert.equal(await button(view).getAttribute("aria-pressed"), "true");
      }
      await topic.click();
      assert.equal(await page.getByTestId("active-topic").count(), 2);
      await shot("topics");
      await page
        .getByRole("button", { name: /^Cache · Interview · 2026-03-03 · Test/ })
        .click();
      assert.equal(await page.evaluate(() => localStorage.topic), undefined);
      await page.evaluate(() => (window.changed = true));
      await topic.click();
      await page.getByText(/Interview metadata changed/).waitFor();
      await page.keyboard.press("Escape");
      await page.evaluate(() => (window.changed = false));
      await source();
      await expectNoRefresh();
      await button("Reload").click();
      await done();
      assert.match(await tag.innerText(), /Cache/);
      await page.evaluate(() => (window.invalid = true));
      await refocus();
      await page.getByText("Previous cards", { exact: true }).waitFor();
      assert.match(
        await page.getByTestId("selection-mode").innerText(),
        /Local only · Reload interview/,
      );
      // A stale interview blocks both routes to a wider grant.
      await page.getByTestId("selection-mode").click();
      await page.getByTestId("mode-local").click();
      await page.getByTestId("mode-assisted").click();
      await page
        .locator("#suggestions")
        .getByText(/Local only · Reload interview/)
        .waitFor();
      await page.locator("#knowledge summary").click();
      assert.equal(await button("Use facts for all interviews").count(), 0);
      assert.deepEqual(await page.evaluate(() => window.knowledgeActions), []);
      await done();
      await source();
      assert(!(await page.getByLabel("Use previous cards once").isChecked()));
      await page.getByLabel("Use previous cards once").check();
      await done();
      await refocus();
      await source();
      assert(!(await page.getByLabel("Use previous cards once").isChecked()));
      await done();
      await page.evaluate(() => (window.invalid = false));
      await refocus();
      await page
        .getByText("Previous cards", { exact: true })
        .waitFor({ state: "hidden" });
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
      await topic.filter({ hasText: "Cache" }).waitFor();
      assert.equal(await page.getByText(a, { exact: true }).count(), 0);
      assert.match(await tag.innerText(), /Cache/);
      assert(await toggle.isDisabled());
      const notice = button("Live suggestions details");
      await notice.waitFor();
      for (const control of [
        notice,
        page.getByLabel("Accept Terms of Use"),
        toggle,
      ]) {
        assert(
          await control.evaluate((el) => {
            const r = el.getBoundingClientRect();
            return (
              r.top >= 0 &&
              r.bottom <= innerHeight &&
              r.left >= 0 &&
              r.right <= innerWidth &&
              [r.top + 1, r.bottom - 1].every((y) =>
                el.contains(document.elementFromPoint(r.left + r.width / 2, y)),
              )
            );
          }),
        );
      }
      await shot("terms-ready");
      await page.getByLabel("Accept Terms of Use").click();
      const checkTiming = async (single) => {
        await page.getByTestId("selection-mode").click();
        assert.match(await button("Answer timing").innerText(), /Automatic/);
        assert.equal(
          await page.getByText(/Include two answered cards/).count(),
          single ? 1 : 0,
        );
        await done();
      };
      await shot("restart");
      assert.equal(await refreshes(), 0);
      await page.evaluate(() => (window.single = true));
      await refocus();
      await checkTiming(true);
      assert(await toggle.isEnabled());
      assert.equal(await page.evaluate(() => window.starts.length), 0);
      await page.evaluate(() => (window.single = false));
      await refocus();
      await checkTiming(false);
      await button("All Q&A").click();
      await pick("Company, role or topic", /Interview · 2026-03-01/);
      await page.getByText("Unsupported interview format.").waitFor();
      assert.match(await topic.innerText(), /Cache/);
      await library.getByText("Question example 0").waitFor();
      await pick("Company, role or topic", /Interview · 2026-03-02/);
      assert.match(await tag.innerText(), /Second/);
      await button("All Q&A").click();
      await page.getByText("Question second 0").waitFor();
      await shot("library");
      await button("Live").click();
      await holdRefresh();
      await page.evaluate(() => (window.single = true));
      await toggle.click();
      await releaseRefresh();
      await page.getByText(/Interview updated/).waitFor();
      assert.equal(await page.evaluate(() => window.starts.length), 0);
      await done();
      await checkTiming(true);
      await page.evaluate(() => (window.invalid = true));
      await toggle.click();
      await page.getByLabel("Use previous cards once").waitFor();
      await shot("failure");
      await done();
      assert(await toggle.isDisabled());
      await source();
      await page.getByLabel("Use previous cards once").check();
      await done();
      await page.getByText("Previous cards", { exact: true }).waitFor();
      await notice.focus();
      assert.doesNotMatch(
        await page.getByRole("tooltip").innerText(),
        /OpenAI/,
      );
      await page.keyboard.press("Escape");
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
      const count = await refreshes();
      await holdRefresh();
      assert(await toggle.isEnabled());
      await toggle.click();
      assert(await toggle.isDisabled());
      await expectNoRefresh();
      await page.evaluate(() => (window.preparing = true));
      await releaseRefresh();
      await page.getByText("Preparing…").waitFor();
      await expectNoRefresh();
      await page.evaluate(() => (window.preparing = false));
      await page.getByRole("article").filter({ hasText: "Answer 0" }).waitFor();
      assert.equal(await refreshes(), count + 2);
      await expectNoRefresh();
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
      await page.evaluate(() => {
        window.frame.status = "Finalizing";
        window.frame.sequence++;
      });
      await page.getByText("Finalizing…").waitFor();
      await expectNoRefresh();
      await page.evaluate(() => {
        window.frame.status = "Saved";
        window.frame.path = "/mock/archive/example";
        window.frame.sequence++;
      });
      await button("Back to home").waitFor();
      await expectNoRefresh();
      await button("Back to home").click();
      await button("Start session").waitFor();
      await checkLuna({ page, shot, button, toggle, pick, done });
      await checkKnowledgeFolder({ page, shot, button, toggle, done });
      await source();
      // Retain distinct native identities through JSON → Memora → interview → JSON.
      await pick("Library source", "Local JSON");
      await page.getByLabel("Import JSON").setInputFiles({
        name: "local.json",
        mimeType: "application/json",
        buffer: Buffer.from(
          JSON.stringify([
            {
              documentKey: "guide",
              blockKey: "1",
              question: "Other",
              answer: "Other",
              tags: ["company:example"],
            },
          ]),
        ),
      });
      await button("Replace").waitFor();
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
      await pick(
        "Company, role or topic",
        "Example · Interview · 2026-03-03 · Test",
      );
      await topic.filter({ hasText: "Example" }).waitFor();
      assert.equal(await page.getByText(a, { exact: true }).count(), 0);
      await pick("Company, role or topic", "Use Local JSON");
      await page
        .getByTestId("source-summary")
        .filter({ hasText: "Local JSON" })
        .waitFor();
      await toggle.click();
      await button("Stop").waitFor();
      assert.equal(
        await page.evaluate(() => window.starts.at(-1).libraryId),
        "json-id",
      );
      await toggle.click();
      await topic.waitFor();
      await pick("Company, role or topic", "Use Memora");
      await page
        .getByTestId("source-summary")
        .filter({ hasText: "browse only" })
        .waitFor();
      assert.equal(await page.evaluate(() => window.loads), 2);
      await toggle.click();
      await button("Stop").waitFor();
      const browse = await page.evaluate(() => window.starts.at(-1));
      assert(
        browse.libraryId === "memora-id" &&
          !browse.allow &&
          browse.provider === "browse" &&
          !browse.tag,
      );
      await toggle.click();
      await topic.waitFor();
      // A replacement browse login lacks a bearer. Search must leave Browse reachable.
      await source();
      await page.locator("[name=origin]").fill("https://browse.invalid");
      await page.locator("[name=password]").fill("mock");
      await button("Load library").click();
      await pick("Library source", "Memora · search");
      await done();
      assert(await toggle.isDisabled());
      await pick("Company, role or topic", "Use Memora");
      assert.equal(await page.evaluate(() => window.loads), 3);
      await toggle.click();
      await button("Stop").waitFor();
      const noBearer = await page.evaluate(() => window.starts.at(-1));
      assert(noBearer.provider === "browse" && !noBearer.allow);
      await toggle.click();
      await topic.waitFor();
      // Deliver a delayed catalog after revocation. No old rows may reappear.
      await page.evaluate(() => (window.holdCatalog = true));
      await topic.click();
      await page.waitForFunction(() => !!window.releaseCatalog);
      await page.keyboard.press("Escape");
      await source();
      await pick("Library source", "Interview folder");
      await button("Disconnect").click();
      await connect.waitFor();
      await done();
      assert(await toggle.isDisabled());
      await page.evaluate(() => window.releaseCatalog());
      await topic.click();
      await find.fill("role:test");
      await grant.waitFor();
      assert.equal(await available.count(), 0);
      await page.keyboard.press("Escape");
      await page.reload();
      await page
        .getByTestId("source-summary")
        .filter({ hasText: "Sample library" })
        .waitFor();
      // An unavailable saved folder remains removable without a local interview.
      await page.evaluate(
        () =>
          (sessionStorage.pack = JSON.stringify({
            folder: true,
            count: 0,
            revision: "missing",
            name: "Missing",
            error: "Reconnect the Knowledge folder.",
          })),
      );
      await page.reload();
      await page
        .getByText("Reconnect the Knowledge folder.", { exact: true })
        .waitFor();
      await button("Settings").click();
      await page.getByTestId("section-suggestions").click();
      await page.locator("#knowledge summary").click();
      assert.equal(await button("Use facts for all interviews").count(), 0);
      await button("Reconnect…").click();
      assert.equal(await button("Allow for this topic").count(), 0);
      await button("Disconnect folder").click();
      await page.locator("#knowledge").waitFor({ state: "detached" });
      assert.deepEqual(errors, []);
      await page.close();
      console.log("Interview mock IPC passed", width, height, colorScheme);
    }
} finally {
  await browser.close();
  await server.close();
}
