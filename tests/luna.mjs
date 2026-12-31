import assert from "node:assert/strict";

// Synthetic folder, mock IPC. Feed both completion orders through normal snapshots.
export async function checkLuna({ page, shot, button, toggle, pick, done }) {
  const mode = page.getByTestId("selection-mode");
  const configured = mode.filter({ hasText: "AI-assisted" });
  const offline = mode.filter({ hasText: "Local" });
  const local = page.getByTestId("answer-local");
  const ai = page.getByTestId("answer-assisted");
  const dot = ai.getByRole("img", { name: "Different answer available" });
  const reader = page.locator(".reading");
  const question = page.getByLabel("Question", { exact: true });
  const update = async (patch, add = false) => {
    await page.evaluate(
      ({ patch, add }) => {
        const frame = window.frame;
        if (add) frame.turns.push(patch);
        else Object.assign(frame.turns.at(-1), patch);
        frame.sequence++;
      },
      { patch, add },
    );
  };
  const waitSelected = async (tab) =>
    tab.and(page.locator('[aria-selected="true"]')).waitFor();
  const card = (n, question, answer) => ({
    documentKey: "guide",
    blockKey: "q" + n,
    question,
    answer,
    tags: [],
  });
  const one = card(
      1,
      "How do cache entries expire?",
      "Set a time limit. " +
        "A reader can fetch a fresh copy after expiry. ".repeat(36),
    ),
    two = card(
      2,
      "How does invalidation work?",
      "Remove stale entries after a write. ".repeat(35),
    );
  const pending = { status: "Pending" },
    match = { status: "Library", card: two };
  const turn = (id, result, cards, luna) => ({
    turnId: id,
    revision: 1,
    text: "How do we keep cached data fresh?",
    result,
    cards,
    luna,
  });
  await configured.waitFor();
  assert.equal(await page.getByTestId("luna-consent").count(), 0);
  await shot("luna-ready");
  await configured.click();
  await page.getByTestId("mode-local").waitFor();
  await shot("luna-settings");
  await page.getByTestId("mode-local").click();
  await done();
  await offline.waitFor();
  await toggle.click();
  await button("Stop").waitFor();
  assert(await page.evaluate(() => !window.starts.at(-1).luna));
  await toggle.click();
  await offline.waitFor();
  await page.reload();
  await offline.waitFor();
  await offline.click();
  const choose = page.getByTestId("choose-luna-file"),
    forget = page.getByTestId("forget-luna-file");
  await page.evaluate(() => (window.cancelKey = true));
  await choose.click();
  assert.equal(await forget.count(), 0);
  await page.evaluate(() => {
    window.cancelKey = false;
    window.invalidKey = true;
  });
  await choose.click();
  await page
    .getByText("Choose a readable file containing OPENAI_KEY.")
    .waitFor();
  await page.evaluate(() => (window.invalidKey = false));
  await choose.click();
  await forget.waitFor();
  await shot("luna-key");
  await done();
  await configured.waitFor();
  await page.reload();
  await configured.waitFor();
  await configured.click();
  await forget.click();
  await forget.waitFor({ state: "detached" });
  await done();
  await offline.waitFor();
  await offline.click();
  await page.getByTestId("mode-assisted").click();
  await done();
  await configured.waitFor();
  await toggle.click();
  await button("Stop").waitFor();
  const opts = await page.evaluate(() => window.starts.at(-1));
  assert.deepEqual(opts.luna, {
    provider: "folder",
    mode: "device",
    revision: opts.revision,
    tag: opts.tag,
  });
  await update({
    ...turn("early-1", "Library", [one], undefined),
    prefix: true,
  });
  await page.evaluate(() => {
    window.frame.liveId = "early-1";
    window.frame.sequence++;
  });
  await reader.getByText(one.question).waitFor();
  assert.equal(await ai.count(), 0);
  await reader.press("ArrowDown");
  await button("Follow live").waitFor();
  await reader.evaluate((el) => (el.scrollTop = 111));
  await update(
    { ...turn("final", "Library", [one, two], pending), previewId: "early-1" },
    true,
  );
  await page.evaluate(() => {
    window.frame.liveId = "final";
    window.frame.sequence++;
  });
  await waitSelected(local);
  assert.equal(await reader.evaluate((el) => el.scrollTop), 111);
  await reader.evaluate((el) => (el.scrollTop = 0));
  await button("Follow live").click();
  await question.focus();
  await update({ luna: match });
  await dot.waitFor();
  assert(await question.evaluate((el) => el === document.activeElement));
  await shot("luna-different");
  await local.focus();
  await page.keyboard.press("ArrowRight");
  await waitSelected(ai);
  await reader.getByText(two.question).waitFor();
  await ai.press("ArrowLeft");
  await waitSelected(local);
  assert.equal(await dot.count(), 0);
  assert.equal(await button("Follow live").count(), 0);
  await reader.getByRole("button", { name: /invalidation/ }).click();
  await reader.evaluate((el) => (el.scrollTop = 117));
  await ai.click();
  await reader.evaluate((el) => (el.scrollTop = 61));
  await button("All Q&A").click();
  await button("Live").click();
  await waitSelected(ai);
  assert.equal(await reader.evaluate((el) => el.scrollTop), 61);
  await local.click();
  assert.equal(await reader.evaluate((el) => el.scrollTop), 117);
  await update(turn("next", "Searching…", [], match), true);
  await page.evaluate(() => {
    window.frame.liveId = "next";
    window.frame.sequence++;
  });
  await button("New question").click();
  await reader.getByText("Searching…").waitFor();
  await update({ result: "No match" });
  await waitSelected(ai);
  await shot("luna-auto");
  await local.click();
  await reader.getByText("No match").waitFor();
  await question.focus();
  await page.keyboard.press("Escape");
  await local.focus();
  await page.keyboard.press("Alt+ArrowUp");
  await reader.getByRole("button", { name: /invalidation/ }).waitFor();
  await button("New question").click();
  await waitSelected(local);
  await toggle.click();
  await configured.waitFor();
  await page.getByTestId("input-summary").click();
  await pick("Audio input", "Type questions");
  await done();
  await configured.waitFor();
  await toggle.click();
  await reader.getByText("Question", { exact: true }).waitFor();
  await question.fill("How do we keep cached data fresh?");
  await question.press("Enter");
  await page.waitForFunction(
    () => window.asked === "How do we keep cached data fresh?",
  );
  assert(
    await page.evaluate(
      () =>
        window.starts.at(-1).luna.mode === "typed" &&
        window.starts.at(-1).earlyPack === "/mock/pack",
    ),
  );
  await update(turn("typed", "No match", [], pending));
  await waitSelected(local);
  await update({ luna: match });
  await waitSelected(ai);
  await shot("luna-typed");
  await update(turn("override", "Searching…", [], pending), true);
  await local.click();
  await reader.getByText("Searching…").waitFor();
  await local.click();
  await update({ result: "No match", luna: match });
  await reader.getByText("No match").waitFor();
  await waitSelected(local);
  await update(turn("same", "Library", [two], match), true);
  await reader.getByText(two.question).waitFor();
  assert.equal(await dot.count(), 0);
  for (const status of ["No match", "Unavailable"]) {
    await update(turn(status, "Library", [one], { status }), true);
    await page
      .getByTestId("answer-panel")
      .and(page.locator('[data-turn="' + status + '"]'))
      .waitFor();
    await reader.getByText(one.question).waitFor();
    assert.equal(await dot.count(), 0);
    await ai.click();
    await reader
      .getByText(
        status === "No match" ? status : "AI-assisted selection unavailable",
      )
      .waitFor();
    await shot("luna-" + status);
    await local.click();
  }
  await toggle.click();
  await configured.waitFor();
  await page.getByTestId("input-summary").click();
  await pick("Audio input", "Listen to the call");
  await done();
}
