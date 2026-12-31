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
  const earlyLocal =
    /Local suggestions.*AI-assisted matching waits for the final question/;
  assert.match(await page.getByTestId("timing").innerText(), earlyLocal);
  await shot("luna-ready");
  await configured.click();
  await page.getByTestId("mode-local").waitFor();
  await page.locator("#suggestions button[aria-pressed=true]:focus").waitFor();
  assert.equal(await page.getByTestId("section-selection").count(), 0);
  assert.match(await page.locator("#suggestions").innerText(), earlyLocal);
  await shot("luna-settings");
  await pick("Answer timing", "After speech");
  await page.getByTestId("mode-local").click();
  assert.match(await button("Answer timing").innerText(), /After speech/);
  await pick("Answer timing", "Automatic");
  await done();
  await offline.waitFor();
  await page.locator(".selection-mode:focus").waitFor();
  await toggle.click();
  await button("Stop").waitFor();
  assert(await page.evaluate(() => !window.starts.at(-1).luna));
  await toggle.click();
  await offline.waitFor();
  await page.reload();
  await offline.waitFor();
  await offline.click();
  const choose = page.getByTestId("choose-luna-file"),
    remove = page.getByTestId("remove-key"),
    confirm = page.getByTestId("confirm-remove"),
    replace = page.getByTestId("replace-key"),
    pane = page.locator("#suggestions"),
    advanced = pane
      .locator(":scope > details > summary")
      .filter({ hasText: "Advanced" }),
    plain = page.getByTestId("mode-local"),
    assisted = page.getByTestId("mode-assisted"),
    field = page.getByLabel("OpenAI API key", { exact: true });
  assert.doesNotMatch(await pane.innerText(), /OpenAI|Keychain/);
  assert.equal(await pane.locator("#suggestion-setup").count(), 1);
  await pane.getByText("E5 selected").waitFor();
  await shot("luna-local");
  await assisted.press("Enter");
  await advanced.click();
  await page.evaluate(() => (window.cancelKey = true));
  await choose.click();
  await pane.getByText("Runtime key configured").waitFor();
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
  await pane.getByText("Key file saved").waitFor();
  await shot("luna-key");
  await done();
  await configured.waitFor();
  await page.reload();
  await configured.waitFor();
  await configured.click();
  await remove.click();
  await confirm.click();
  assert.equal(await plain.getAttribute("aria-pressed"), "true");
  await done();
  await offline.waitFor();
  await page.evaluate(() => {
    sessionStorage.noPack = "1";
    localStorage.removeItem("cardSelection");
  });
  await page.reload();
  await offline.click();
  await assisted.press("Space");
  await field.waitFor();
  assert.equal(await field.getAttribute("type"), "password");
  await shot("luna-first");
  const dummy = "sk-synthetic-fixture-for-tests";
  await field.fill(dummy);
  await plain.click();
  await assisted.click();
  assert.equal(await field.inputValue(), "");
  await field.fill(dummy);
  await page.getByTestId("section-suggestions").click();
  await page.getByTestId("section-suggestions").click();
  assert.equal(await field.inputValue(), "");
  await field.fill(dummy);
  await field.press("Escape");
  await offline.click();
  assert.equal(await field.inputValue(), "");
  await field.fill("invalid");
  await field.press("Enter");
  await pane.getByRole("alert").waitFor();
  await field.fill("   " + dummy + " ");
  await field.press("Enter");
  await pane.getByText("Key saved in Keychain").waitFor();
  assert.equal(await page.evaluate(() => window.starts.length), 0);
  await shot("luna-no-pack");
  await done();
  await offline.click();
  await pane.getByText("Set up E5", { exact: true }).click();
  await pane.getByText("Download & enable").waitFor();
  await shot("luna-e5");
  await pane.locator("#suggestion-setup").getByText("Advanced").click();
  await button("Choose offline E5 pack").click();
  await pane.getByText(/E5 selected/).waitFor();
  await shot("luna-saved");
  await done();
  await configured.waitFor();
  await configured.click();
  await replace.click();
  await field.fill(dummy);
  await field.press("Escape");
  await replace.click();
  assert.equal(await field.inputValue(), "");
  await page.evaluate(() => (window.invalidKey = true));
  await field.fill(dummy);
  await page.getByTestId("save-key").click();
  await pane.getByRole("alert").waitFor();
  await field.fill("");
  await shot("luna-error");
  await button("Cancel").click();
  await remove.click();
  await confirm.click();
  await pane.getByRole("alert").waitFor();
  await button("Cancel").click();
  await page.evaluate(() => (window.invalidKey = false));
  await replace.click();
  await field.fill(dummy + "-second");
  await page.getByTestId("save-key").click();
  await replace.waitFor();
  assert.equal(await page.evaluate(() => window.saves), 2);
  assert(
    await page.evaluate(
      () =>
        !JSON.stringify([localStorage, sessionStorage, window.starts]).includes(
          "sk-synthetic",
        ),
    ),
  );
  await plain.click();
  await done();
  await page.evaluate(() => {
    delete sessionStorage.noPack;
  });
  await page.reload();
  await offline.waitFor();
  await offline.click();
  assert(!(await page.evaluate(() => window.check)));
  await assisted.click();
  await pane.getByText("Key saved in Keychain").waitFor();
  await done();
  await configured.waitFor();
  assert.equal(await page.evaluate(() => window.check), 1);
  await page.evaluate(() => (sessionStorage.unreadable = "1"));
  await page.reload();
  await offline.waitFor();
  assert(!(await page.evaluate(() => window.check)));
  await page.evaluate(() => {
    delete sessionStorage.unreadable;
    delete localStorage.cardSelection;
  });
  const checking = mode.filter({ hasText: "Checking…" });
  await page.evaluate(() => {
    sessionStorage.holdPack = "1";
    sessionStorage.holdKey = "1";
  });
  await page.reload();
  await page.waitForFunction(() => !!window.releasePack && !!window.releaseKey);
  await checking.waitFor();
  assert(await toggle.isDisabled());
  await page.evaluate(() => {
    delete sessionStorage.holdPack;
    window.releasePack();
  });
  await page.waitForFunction(() => !!window.releaseKey);
  await checking.waitFor();
  assert(await toggle.isDisabled());
  await shot("luna-checking");
  await checking.click();
  await plain.click();
  await done();
  await offline.waitFor();
  assert(await toggle.isEnabled());
  await page.evaluate(() => {
    delete sessionStorage.holdKey;
    window.releaseKey();
  });
  await offline.click();
  await assisted.click();
  await done();
  await configured.waitFor();
  await page.evaluate(() => {
    sessionStorage.noPack = "1";
    sessionStorage.holdKey = "1";
  });
  await page.reload();
  await page.waitForFunction(() => !!window.releaseKey);
  await offline.waitFor();
  assert(await toggle.isEnabled());
  assert.equal(await page.evaluate(() => window.check), 1);
  await toggle.click();
  await button("Stop").waitFor();
  assert(await page.evaluate(() => !window.starts.at(-1).luna));
  await toggle.click();
  await offline.waitFor();
  await page.evaluate(() => {
    delete sessionStorage.noPack;
    sessionStorage.locked = "1";
  });
  await page.reload();
  await checking.click();
  await pane.getByText("Checking Keychain…").waitFor();
  await replace.click();
  await field.fill(dummy);
  await page.getByTestId("save-key").click();
  await replace.waitFor();
  await page.evaluate(() => {
    delete sessionStorage.holdKey;
    window.releaseKey();
  });
  await done();
  await configured.waitFor();
  await configured.click();
  await pane.getByText("Key saved in Keychain").waitFor();
  await page.evaluate(() => {
    sessionStorage.locked = "1";
  });
  await page.reload();
  await offline.click();
  await pane.getByText("Keychain key unavailable").waitFor();
  await plain.click();
  await assisted.click();
  await done();
  await offline.click();
  await pane.getByText("Keychain key unavailable").waitFor();
  assert.equal(await page.evaluate(() => window.check), 1);
  await shot("luna-denied");
  await page.evaluate(() => {
    sessionStorage.disconnect = "1";
  });
  await page.getByTestId("retry-key").click();
  await pane.getByRole("alert").waitFor();
  await page.evaluate(() => {
    delete sessionStorage.disconnect;
    delete sessionStorage.locked;
    sessionStorage.holdKey = "1";
  });
  await page.getByTestId("retry-key").click();
  await pane.getByText("Checking Keychain…").waitFor();
  await plain.click();
  await done();
  await offline.waitFor();
  assert(await toggle.isEnabled());
  await page.evaluate(() => {
    delete sessionStorage.holdKey;
    window.releaseKey();
  });
  await offline.click();
  assert.equal(await plain.getAttribute("aria-pressed"), "true");
  await assisted.click();
  await pane.getByText("Key saved in Keychain").waitFor();
  await done();
  for (let i = 0; i < 2; i++) {
    await configured.waitFor();
    await toggle.click();
    await button("Stop").waitFor();
    assert(await page.evaluate(() => !!window.starts.at(-1).luna));
    await toggle.click();
    await configured.waitFor();
  }
  assert.deepEqual(
    await page.evaluate(() => [window.check, window.retry]),
    [1, 2],
  );
  await configured.click();
  await remove.click();
  await shot("luna-remove");
  await page.evaluate(() => (window.failPreference = true));
  await confirm.click();
  await pane.getByText("Keychain key unavailable").waitFor();
  await pane.getByText(/Key deleted/).waitFor();
  await done();
  await offline.click();
  await page.evaluate(() => (window.failPreference = false));
  await remove.click();
  await confirm.click();
  assert.equal(await plain.getAttribute("aria-pressed"), "true");
  await done();
  await offline.waitFor();
  await page.reload();
  await offline.click();
  await assisted.click();
  await advanced.click();
  await button("Use runtime key").click();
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
  await pick("Audio input", "WAV replay");
  const suggestions = page.getByTestId("section-suggestions");
  assert.match(await suggestions.innerText(), /Local/);
  await suggestions.click();
  await pane.getByText(/Local only/).waitFor();
  await button("Answer timing").waitFor();
  await shot("luna-replay");
  await page.getByTestId("section-audio").click();
  await pick("Audio input", "Type questions");
  await suggestions.click();
  assert.equal(await button("Answer timing").count(), 0);
  assert.equal(await assisted.getAttribute("aria-pressed"), "true");
  await plain.click();
  await pane.getByText(/Typed questions need E5 only/).waitFor();
  await shot("luna-typed-settings");
  await assisted.click();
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
