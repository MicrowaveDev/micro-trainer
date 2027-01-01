import assert from "node:assert/strict";

// Synthetic folder, mock IPC. Feed both completion orders through normal snapshots.
export async function checkLuna({ page, shot, button, toggle, pick, done }) {
  const mode = page.getByTestId("selection-mode");
  const configured = mode.filter({ hasText: /^Local \+ AI-assisted\s*$/ });
  const offline = mode.filter({ hasText: /^Local(?! \+)/ });
  const focused = async (control) => {
    await control.and(page.locator(":focus")).waitFor();
    assert(
      await control.evaluate((el) => {
        const rect = el.getBoundingClientRect();
        return (
          rect.top >= 0 &&
          rect.bottom <= innerHeight &&
          rect.left >= 0 &&
          rect.right <= innerWidth &&
          el.contains(document.elementFromPoint(rect.left + 5, rect.top + 5))
        );
      }),
    );
  };
  const summary = page.locator("#suggestion-setup[open] > summary");
  const section = page.getByTestId("section-suggestions");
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
  assert.doesNotMatch(
    await page.locator(".readiness").innerText(),
    /during English|after speech|select or draft/,
  );
  const disclosure = page.locator(".readiness .disclosure");
  assert.equal(await disclosure.count(), 0);
  const guide = button("Live suggestions details");
  await guide.waitFor();
  await shot("luna-ready");
  const hint = page.getByRole("tooltip");
  await guide.hover();
  await hint.waitFor();
  assert.match(
    await hint.innerText(),
    /OpenAI receives.*10 Q&A pairs.*Charges apply.*retain data.*mistakes/,
  );
  await guide.click();
  await page.mouse.move(0, 0);
  await shot("live-info");
  assert(await hint.isVisible());
  await page.keyboard.press("Escape");
  assert.equal(await hint.count(), 0);
  await guide.press("Shift+Tab");
  await guide.focus();
  await hint.waitFor();
  await page.keyboard.press("Tab");
  assert.equal(await hint.count(), 0);
  await configured.click();
  await page.getByTestId("mode-local").waitFor();
  await page.locator("#suggestions button[aria-pressed=true]:focus").waitFor();
  assert.equal(await page.getByTestId("section-selection").count(), 0);
  assert.match(
    await page.locator("#suggestions .scope").innerText(),
    /OpenAI may receive and retain questions and cards.*Charges apply/,
  );
  await button("AI-assisted answers details").focus();
  assert.match(
    await page.getByRole("tooltip").innerText(),
    /typed or final Call questions.*10 sources.*select a prepared answer or draft/,
  );
  await page.keyboard.press("Escape");
  await button("Local timing details").focus();
  assert.match(
    await page.getByRole("tooltip").innerText(),
    /AI-assisted matching always waits/,
  );
  await page.keyboard.press("Escape");
  await shot("luna-settings");
  await section.click();
  assert.match(await section.innerText(), /Local \+ AI-assisted/);
  assert(
    await section.evaluate(
      (el) =>
        el.scrollWidth <= el.clientWidth && el.scrollHeight <= el.clientHeight,
    ),
  );
  await shot("luna-summary");
  await section.click();
  await pick("Answer timing", "After speech");
  await page.getByTestId("mode-local").click();
  assert.match(await button("Answer timing").innerText(), /After speech/);
  await pick("Answer timing", "Automatic");
  await done();
  await offline.waitFor();
  await focused(mode);
  assert.equal(await mode.innerText(), "Local");
  assert.equal(await disclosure.count(), 0);
  await shot("local-ready");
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
    keyRow = pane.locator("#key-setup > summary"),
    advanced = pane
      .locator("#key-setup details > summary")
      .filter({ hasText: "Advanced" }),
    plain = page.getByTestId("mode-local"),
    assisted = page.getByTestId("mode-assisted"),
    field = page.getByLabel("OpenAI API key", { exact: true });
  assert.match(
    await pane.innerText(),
    /OpenAI.*Current, new and edited facts qualify for all interviews and topics, regardless of tags/s,
  );
  assert.equal(await pane.locator("#suggestion-setup").count(), 1);
  await pane.getByText("Downloaded", { exact: true }).waitFor();
  await shot("luna-local");
  assert.equal(await pane.locator("#knowledge").count(), 0);
  await assisted.press("Enter");
  await pane.locator("#knowledge").getByText("Automatic").waitFor();
  assert.deepEqual(await page.evaluate(() => window.knowledgeActions), [
    "adopt",
  ]);
  assert(!(await replace.isVisible()));
  await keyRow.click();
  await advanced.click();
  await page.evaluate(() => (window.cancelKey = true));
  await choose.click();
  await pane.getByText("Runtime key").waitFor();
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
  await pane.getByText("Saved file").waitFor();
  await shot("luna-key");
  await done();
  await configured.waitFor();
  await page.reload();
  await configured.waitFor();
  await configured.click();
  await keyRow.click();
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
  // Settings moves focus to the selected mode on the next animation frame.
  await plain.and(page.locator(":focus")).waitFor();
  await assisted.press("Space");
  await field.waitFor();
  assert.equal(await field.getAttribute("type"), "password");
  await shot("luna-first");
  await done();
  const context = () =>
    page.locator(".pick.tag, [data-testid=input-summary]").allInnerTexts();
  const before = await context();
  assert.equal(before.length, 2);
  assert.equal(await mode.innerText(), "Local · Add key · Set up search");
  await shot("luna-both");
  await mode.click();
  await focused(field);
  assert(
    await pane.evaluate(
      (el) =>
        el.querySelector(".scope").getBoundingClientRect().bottom <
        el.querySelector("#luna-input").getBoundingClientRect().top,
    ),
  );
  await shot("luna-key-focus");
  await done();
  await focused(mode);
  assert.deepEqual(await context(), before);
  await page.evaluate(() => {
    delete sessionStorage.noPack;
    sessionStorage.holdPack = "1";
  });
  await page.reload();
  await page.waitForFunction(() => !!window.releasePack);
  assert.equal(await mode.innerText(), "Local · Add key");
  await page.evaluate(() => {
    delete sessionStorage.holdPack;
    window.releasePack();
  });
  await mode.filter({ hasText: /^Local · Add key\s*$/ }).click();
  await focused(field);
  assert(
    await page.evaluate(
      () => !window.check && !window.saves && !window.starts.length,
    ),
  );
  await page.evaluate(() => {
    sessionStorage.noPack = "1";
  });
  await page.reload();
  await mode.filter({ hasText: /Add key · Set up search/ }).press("Enter");
  await focused(field);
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
  await pane.getByText("Keychain", { exact: true }).waitFor();
  assert.equal(await page.evaluate(() => window.starts.length), 0);
  await shot("luna-no-pack");
  await done();
  assert.equal(await mode.innerText(), "Local · Set up search");
  assert.equal(await disclosure.count(), 0);
  await shot("luna-pack-missing");
  await offline.press("Enter");
  await focused(summary);
  await pane.getByText("Download & enable").waitFor();
  assert(!(await replace.isVisible()));
  assert.match(await pane.innerText(), /even for typed questions/);
  assert.equal(await pane.getByText("Required", { exact: true }).count(), 1);
  assert(
    await pane.evaluate((el) => {
      const scope = el.querySelector(".scope").getBoundingClientRect();
      const download = el
        .querySelector("#suggestion-setup .primary")
        .getBoundingClientRect();
      return (
        scope.top >= el.closest(".settings").getBoundingClientRect().top &&
        scope.bottom < download.top &&
        download.bottom <= innerHeight
      );
    }),
  );
  await shot("luna-e5");
  await keyRow.press("Enter");
  await replace.waitFor();
  assert.equal(await summary.count(), 0);
  await pane.locator("#suggestion-setup > summary").press("Enter");
  await focused(summary);
  assert(!(await replace.isVisible()));
  await pane.locator("#suggestion-setup").getByText("Advanced").click();
  await button("Choose temporary folder").click();
  await pane.getByText("Temporary", { exact: true }).waitFor();
  await shot("luna-saved");
  await done();
  await configured.waitFor();
  await focused(mode);
  assert.deepEqual(await context(), before);
  await configured.click();
  await keyRow.click();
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
  await replace.waitFor({ state: "hidden" });
  assert.equal(await page.evaluate(() => window.saves), 2);
  // Only the explicit switch from Local may adopt, never saving or replacing a key.
  assert.deepEqual(await page.evaluate(() => window.knowledgeActions), [
    "adopt",
  ]);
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
  await pane.getByText("Keychain", { exact: true }).waitFor();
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
  await page.evaluate(() => {
    sessionStorage.damaged = "1";
  });
  await page.reload();
  await mode.filter({ hasText: "Local · Check search files" }).click();
  await focused(summary);
  await pane.getByText("Invalid E5 files").waitFor();
  await shot("luna-damaged");
  await page.evaluate(() => {
    delete sessionStorage.damaged;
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
  assert.equal(await disclosure.count(), 0);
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
  assert.equal(await mode.innerText(), "Local · Set up search");
  assert.equal(await disclosure.count(), 0);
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
  await keyRow.click();
  await replace.click();
  await field.fill(dummy);
  await page.getByTestId("save-key").click();
  await replace.waitFor({ state: "hidden" });
  await page.evaluate(() => {
    delete sessionStorage.holdKey;
    window.releaseKey();
  });
  await done();
  await configured.waitFor();
  await configured.click();
  await pane.getByText("Keychain", { exact: true }).waitFor();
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
  await focused(page.getByTestId("retry-key"));
  assert(!(await page.evaluate(() => window.retry)));
  await shot("luna-denied");
  const beforeRetry = await page.evaluate(() => window.knowledgeActions);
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
  assert.deepEqual(
    await page.evaluate(() => window.knowledgeActions),
    beforeRetry,
  );
  await assisted.click();
  await pane.getByText("Keychain", { exact: true }).waitFor();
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
  await keyRow.click();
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
  await page.waitForFunction(() =>
    window.paints?.some((p) => p.data.assisted && p.data.turnId === "final"),
  );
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
  await pane.getByText("Local only · Use typing or Call").waitFor();
  await button("Answer timing").waitFor();
  await shot("luna-replay");
  await page.getByTestId("section-audio").click();
  await pick("Audio input", "Type questions");
  await suggestions.click();
  assert.equal(await button("Answer timing").count(), 0);
  assert.equal(await assisted.getAttribute("aria-pressed"), "true");
  await plain.click();
  await pane.getByText(/Local typing works without/).waitFor();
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
  await reader.getByText("Prepared", { exact: true }).waitFor();
  await shot("luna-typed");
  await update(turn("override", "Searching…", [], pending), true);
  await local.click();
  await reader.getByText("Searching…").waitFor();
  await local.click();
  await update({ result: "No match", luna: match });
  await reader.getByText("No match").waitFor();
  await waitSelected(local);
  await dot.waitFor();
  await update(turn("same", "Library", [two], match), true);
  await reader.getByText(two.question).waitFor();
  assert.equal(await dot.count(), 0);
  for (const status of [
    "No match",
    "Unavailable",
    "Refused",
    "Invalid response",
  ]) {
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
        {
          "No match": status,
          Unavailable: "AI-assisted answers unavailable",
          Refused: "OpenAI declined this question",
          "Invalid response": "Invalid response from OpenAI",
        }[status],
      )
      .waitFor();
    await shot("luna-" + status);
    await local.click();
  }
  const draft = {
    status: "Generated",
    claims: [
      { sentence: "I expire entries after a time limit.", sources: [2] },
      {
        sentence: "I also invalidate stale entries after writes.",
        sources: [1, 2],
      },
    ],
    sources: {
      1: { question: two.question, answer: two.answer },
      2: { question: one.question, answer: one.answer },
    },
  };
  const citation = button("Source 2 for claim 1");
  const source = reader.getByRole("complementary", { name: "Source 2" });
  const painted = async (turnId) =>
    page.evaluate(
      (id) => window.paints?.filter((p) => p.data.turnId === id) ?? [],
      turnId,
    );
  await update(turn("draft", "Searching…", [], pending), true);
  await reader.getByText("Searching…").waitFor();
  await ai.click();
  await reader.getByText("Preparing an answer…").waitFor();
  await update({ luna: draft });
  await citation.waitFor();
  await update({ result: "Library", cards: [one] });
  await page.waitForFunction(() =>
    window.paints?.some(
      (p) => p.action === "generatedShown" && p.data.turnId === "draft",
    ),
  );
  await waitSelected(ai);
  for (const p of await painted("draft")) {
    assert.equal(p.action, "generatedShown");
    assert.deepEqual(p.data, {
      turnId: "draft",
      revision: 1,
      visible: true,
      firstLine: true,
      following: true,
    });
  }
  assert.equal(await reader.locator(".styles,.generate,.match").count(), 0);
  assert(await reader.evaluate((el) => el.scrollWidth <= el.clientWidth));
  await citation.focus();
  await shot("luna-draft");
  await citation.press("Enter");
  await source.getByText(one.question).waitFor();
  assert((await source.textContent()).includes(one.answer));
  await source.locator("button:focus").waitFor();
  assert(await reader.evaluate((el) => el.scrollWidth <= el.clientWidth));
  await shot("luna-source");
  await page.keyboard.press("Escape");
  assert(await citation.evaluate((el) => el === document.activeElement));
  // Make both the draft and the inspected source independently scrollable.
  await update({
    luna: {
      ...draft,
      claims: [
        ...draft.claims,
        { sentence: "I verify the cached result. ".repeat(20), sources: [1] },
      ],
    },
  });
  await button("Source 1 for claim 3").waitFor();
  await reader.evaluate((el) => (el.scrollTop = 42));
  const scrollTop = () => reader.evaluate((el) => el.scrollTop);
  assert.equal(await scrollTop(), 42);
  for (const exit of ["Local", "All Q&A", "Escape", "Settings"]) {
    const original = await scrollTop();
    await citation.click();
    await source.locator("button:focus").waitFor();
    await reader.evaluate((el) => (el.scrollTop = 500));
    assert((await scrollTop()) > original);
    if (exit === "Local") {
      await local.click();
      await ai.click();
    } else if (exit === "Escape") {
      await reader.press("Escape");
      assert(await citation.evaluate((el) => el === document.activeElement));
    } else if (exit === "Settings") {
      await button("Settings").click();
      await done();
    } else {
      await button("All Q&A").click();
      await button("Live").click();
    }
    await citation.waitFor();
    assert.equal(await source.count(), 0);
    assert.equal(await scrollTop(), original, exit);
  }
  await button("Source 1 for claim 2").click();
  await reader.getByText(two.question).waitFor();
  await button("Close source 1").click();
  await citation.click();
  await update({ revision: 2, luna: pending, cards: [], result: "Searching…" });
  await reader.getByText("Searching…").waitFor();
  await waitSelected(local);
  assert.equal(await source.count(), 0);
  await update({ revision: 1, luna: draft });
  await page.waitForFunction(
    () => window.lastSnapshot === window.frame.sequence,
  );
  await reader.getByText("Searching…").waitFor();
  assert.equal(await citation.count(), 0);
  await update({ revision: 2, luna: draft, result: "No match" });
  await dot.waitFor();
  await waitSelected(local);
  await ai.click();
  await citation.waitFor();
  assert.equal(await source.count(), 0);
  await button("Follow live").click();
  await update(turn("draft-auto", "No match", [], pending), true);
  await reader.getByText("No match").waitFor();
  await update({ luna: draft });
  await citation.waitFor();
  await waitSelected(ai);
  await page.waitForFunction(() =>
    window.paints?.some(
      (p) => p.action === "generatedShown" && p.data.turnId === "draft-auto",
    ),
  );
  await local.click();
  await reader.getByText("No match").waitFor();
  assert.equal(await dot.count(), 0);
  await update(turn("behind", "Library", [one], pending), true);
  await reader.getByText(one.question).waitFor();
  await button("All Q&A").click();
  await update({ luna: draft });
  await page.locator(".answer-dot").waitFor({ state: "attached" });
  assert.equal(await page.getByText(/I expire entries/).count(), 0);
  assert(!(await painted("behind")).some((p) => p.action === "generatedShown"));
  await shot("luna-all");
  await button("Live").click();
  await waitSelected(local);
  await dot.waitFor();
  await page.evaluate(() => {
    Object.defineProperty(document, "visibilityState", {
      configurable: true,
      value: "hidden",
    });
  });
  await ai.click();
  await citation.waitFor();
  await page.evaluate(
    () =>
      new Promise((resolve) =>
        requestAnimationFrame(() => requestAnimationFrame(() => resolve())),
      ),
  );
  await local.click();
  await dot.waitFor();
  assert(!(await painted("behind")).some((p) => p.action === "generatedShown"));
  await page.evaluate(() => {
    delete document.visibilityState;
    document.dispatchEvent(new Event("visibilitychange"));
  });
  await ai.click();
  await citation.waitFor();
  await page.waitForFunction(() =>
    window.paints?.some(
      (p) => p.action === "generatedShown" && p.data.turnId === "behind",
    ),
  );
  await local.click();
  await reader.getByText(one.question).waitFor();
  assert.equal(await dot.count(), 0);
  await update(turn("first", "Searching…", [], draft), true);
  await reader.getByText("Searching…").waitFor();
  await dot.waitFor();
  await update({ result: "No match" });
  await waitSelected(ai);
  await citation.waitFor();
  assert(
    !(await page.evaluate(() =>
      JSON.stringify(localStorage).includes("I expire entries"),
    )),
  );
  await toggle.click();
  await configured.click();
  const knowledge = page.locator("#knowledge");
  const expand = () => knowledge.locator("summary").click();
  const enable = button("Use facts with AI-assisted");
  const disable = button("Turn sharing off");
  const replacePack = button("Replace pack…");
  await expand();
  await button("Knowledge Pack details").focus();
  await page
    .getByRole("tooltip")
    .getByText(/memory/)
    .waitFor();
  await page.keyboard.press("Escape");
  await page.evaluate(() => (window.packResult = "Lantern".padEnd(120, "X")));
  await button("Attach JSON…").click();
  await disable.waitFor();
  assert(
    await knowledge
      .locator("bdi")
      .evaluate((el) => el.scrollWidth <= el.clientWidth),
  );
  await shot("knowledge-long");
  await disable.waitFor();
  for (const result of ["cancel", "bad"]) {
    await page.evaluate((value) => (window.packResult = value), result);
    await replacePack.click();
    await disable.waitFor();
    assert.match(await knowledge.innerText(), /LanternX/);
  }
  await knowledge.getByRole("alert").waitFor();
  await shot("knowledge-error");
  await page.evaluate(() => (window.packResult = "Lantern Library"));
  await replacePack.click();
  await disable.waitFor();
  await shot("knowledge-loaded");
  await disable.waitFor();
  await shot("knowledge-enabled");
  await done();
  await configured.waitFor();
  const reselect = async () => {
    const selections = await page.evaluate(() => window.selections);
    await button("Company, role or topic").click();
    await page.locator("dialog[open] [aria-pressed=true]").click();
    await configured.waitFor();
    assert.equal(await page.evaluate(() => window.selections), selections);
    assert.doesNotMatch(await mode.innerText(), /Pack/);
  };
  await reselect();
  await button("Company, role or topic").click();
  await page
    .getByRole("dialog")
    .getByRole("button", { name: /^Cache/ })
    .first()
    .click();
  await configured.waitFor();
  assert.doesNotMatch(await mode.innerText(), /Pack/);
  await shot("knowledge-topic");
  await mode.click();
  await expand();
  await disable.click();
  await enable.click();
  await plain.click();
  await knowledge.getByText("Automatic").waitFor();
  await button("Remove pack").waitFor();
  await assisted.click();
  if (!(await disable.isVisible())) await expand();
  await done();
  await configured.waitFor();
  assert.doesNotMatch(
    await page.locator(".readiness").innerText(),
    /OpenAI|Pack|Charges|facts/,
  );
  await shot("automatic-typed");
  await guide.click();
  assert.match(
    await hint.innerText(),
    /OpenAI receives each typed question.*10 sources.*4 pack facts.*Charges apply.*retain data/,
  );
  await shot("automatic-typed-help");
  await page.keyboard.press("Escape");
  assert.equal(await hint.count(), 0);
  await reselect();
  await toggle.click();
  await button("Stop").waitFor();
  const started = await page.evaluate(() => window.starts.at(-1));
  assert.equal(started.automaticKnowledge, true);
  assert.equal(started.knowledge, undefined);
  assert.equal(started.tag, "topic:cache");
  assert.equal(started.luna.tag, started.tag);
  await update(
    turn("pack", "No match", [], {
      status: "Generated",
      claims: [
        {
          sentence: "I set expiry limits. Our team tested cache invalidation.",
          sources: [1, 2],
        },
      ],
      sources: {
        1: { question: one.question, answer: one.answer },
        2: {
          background: true,
          answer: "The team tested cache invalidation after writes.",
        },
      },
    }),
  );
  await citation.click();
  await source.getByText(/Background fact/).waitFor();
  assert(
    await toggle.evaluate((el) => {
      const r = el.getBoundingClientRect();
      return el.contains(
        document.elementFromPoint(r.x + r.width / 2, r.y + r.height / 2),
      );
    }),
  );
  await shot("knowledge-source");
  await toggle.click();
  await configured.click();
  await expand();
  await button("Remove pack").click();
  await button("Attach JSON…").waitFor();
  assert(
    !(await page.evaluate(() =>
      JSON.stringify(localStorage).includes("Lantern"),
    )),
  );
  await done();
  await configured.waitFor();
  await toggle.click();
  await button("Stop").waitFor();
  assert(!("knowledge" in (await page.evaluate(() => window.starts.at(-1)))));
  await toggle.click();
  await configured.waitFor();
  await page.getByTestId("input-summary").click();
  await pick("Audio input", "Listen to the call");
  await done();
  await configured.click();
  await expand();
  await button("Attach JSON…").click();
  await enable.click();
  await done();
  await configured.waitFor();
  assert.equal(await disclosure.count(), 0);
  await shot("knowledge-call");
  await guide.click();
  assert.match(await hint.innerText(), /4 pack facts/);
  await page.keyboard.press("Escape");
  await mode.click();
  await plain.click();
  await expand();
  await button("Remove pack").click();
  await knowledge.waitFor({ state: "detached" });
  await assisted.click();
  await done();
}
