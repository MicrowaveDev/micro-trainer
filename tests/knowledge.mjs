import assert from "node:assert/strict";

export async function checkKnowledgeFolder({
  page,
  shot,
  button,
  toggle,
  done,
}) {
  const mode = page
    .getByTestId("selection-mode")
    .filter({ hasText: /Local \+ AI-assisted\s*$/ });
  const row = page.locator("#knowledge");
  const open = async () => {
    await mode.click();
    await row.locator("summary").click();
  };
  const enable = button("Use facts with AI-assisted");
  const disable = button("Turn sharing off");
  const ai = page.getByTestId("mode-assisted");
  const session = async () => {
    await toggle.click();
    await button("Stop").waitFor();
    const options = await page.evaluate(() => window.starts.at(-1));
    await toggle.click();
    await mode.waitFor();
    return options;
  };
  const broaden = button("Use facts for all interviews");
  const actions = () => page.evaluate(() => window.knowledgeActions);
  const scope = page.locator("#ai-disclosure");
  const status = row.getByRole("status");
  const inspect = async () => {
    const before = await actions();
    assert.equal(await ai.getAttribute("aria-pressed"), "true");
    await ai.click();
    await ai.press("Enter");
    const help = button("AI-assisted answers details");
    const tip = page.getByRole("tooltip");
    await help.hover();
    await tip.waitFor();
    await help.click();
    await page.mouse.move(1, 1);
    assert.match(await tip.innerText(), /10 sources/);
    await page.keyboard.press("Escape");
    assert.equal(await tip.count(), 0);
    await help.and(page.locator(":focus")).waitFor();
    await row.locator("summary").press("Enter");
    await broaden.waitFor();
    assert.match(
      await row.innerText(),
      /current, new and edited facts across all interviews and topics, regardless of tags/,
    );
    const packHelp = button("Knowledge Pack details");
    await packHelp.focus();
    await tip.waitFor();
    await page.keyboard.press("Escape");
    await page.keyboard.press("Tab");
    await broaden.and(page.locator(":focus")).waitFor();
    assert(
      await broaden.evaluate((el) => {
        const r = el.getBoundingClientRect();
        return (
          r.top >= 0 &&
          r.bottom <= innerHeight &&
          el.contains(document.elementFromPoint(r.left + 5, r.top + 5))
        );
      }),
    );
    assert.deepEqual(await actions(), before);
  };
  // Restored AI without a grant. Reading the controls must leave Start card-only.
  await page.evaluate(() => {
    delete sessionStorage.pack;
    delete sessionStorage.approval;
  });
  await page.reload();
  await mode.click();
  await shot("after163");
  assert.equal(await status.innerText(), "Off");
  assert.doesNotMatch(await scope.innerText(), /facts/i);
  await inspect();
  await shot("expanded163");
  await done();
  const cards = await session();
  assert(cards.luna && !cards.knowledge && !cards.automaticKnowledge);
  await open();
  await page.evaluate(() => (window.failGrant = true));
  await broaden.click();
  await row.getByRole("alert").waitFor();
  await broaden.and(page.locator(":focus")).waitFor();
  await done();
  const denied = await session();
  assert(denied.luna && !denied.knowledge && !denied.automaticKnowledge);
  await open();
  await page.evaluate(() => (window.failGrant = false));
  await broaden.press("Enter");
  await disable.waitFor();
  assert.deepEqual(await actions(), ["adopt", "adopt"]);
  await done();
  assert.equal((await session()).automaticKnowledge, true);

  // Simulate an upgrade with a remembered scoped approval.
  const restoreTopic = async () => {
    await page.evaluate(() => {
      sessionStorage.pack = JSON.stringify({
        name: "Legacy",
        folder: true,
        count: 2,
        revision: "old",
      });
      sessionStorage.approval = JSON.stringify({
        tag: window.folder.topic ?? "",
        mode: "device",
      });
    });
    await page.reload();
    await mode.waitFor();
    await mode.click();
    assert.equal(await status.innerText(), "This topic");
  };
  await restoreTopic();
  await row.locator("summary").click();
  await disable.click();
  await enable.waitFor();
  await done();
  const withdrawn = await session();
  assert(
    withdrawn.luna && !withdrawn.knowledge && !withdrawn.automaticKnowledge,
  );
  await restoreTopic();
  await row.locator("summary").click();
  await broaden.click();
  await row.getByText("Automatic").waitFor();
  await done();
  const allowed = await session();
  assert(allowed.automaticKnowledge && !allowed.knowledge);
  await restoreTopic();
  assert.match(await scope.innerText(), /questions, cards and facts/);
  await inspect();
  assert.match(await row.innerText(), /Only this interview, topic and input/);
  await disable.waitFor();
  await done();
  const legacy = await session();
  assert.equal(legacy.knowledge, "fresh-token");
  assert(!legacy.automaticKnowledge);
  const keyFailure = page.viewportSize().width === 360;
  await page.evaluate(
    (value) => (window.expired = value),
    keyFailure ? "key" : "scope",
  );
  await toggle.click();
  await page
    .getByText(
      keyFailure ? /AI-assisted key unavailable/ : /Knowledge settings changed/,
    )
    .waitFor();
  const recovered = await session();
  assert(
    recovered.luna && !recovered.knowledge && !recovered.automaticKnowledge,
  );
  await mode.click();
  assert.match(await status.innerText(), /^Off/);
  await inspect();
  await broaden.click();
  await row.getByText("Automatic").waitFor();
  assert.match(await scope.innerText(), /questions, cards and facts/);
  assert.doesNotMatch(await scope.innerText(), /edited|across all/);
  await row.locator("summary").click();
  await shot("automatic-suggestions");
  await done();
  await mode.waitFor();
  assert.doesNotMatch(
    await page.locator(".readiness").innerText(),
    /OpenAI|Pack|Charges|facts/,
  );
  await shot("automatic-live");
  await open();
  await button("Reconnect…").click();
  await row.getByText(/Reviewed facts/).waitFor();
  for (const value of ["bad", "cancel"]) {
    await page.evaluate((v) => (window.packResult = v), value);
    await button("Reconnect…").click();
    await disable.waitFor();
  }
  await page.reload();
  await mode.waitFor();
  const started = await session();
  assert.equal(started.automaticKnowledge, true);
  assert(!started.knowledge);
  await open();
  await page.evaluate(() => (window.failDisconnect = true));
  await disable.click();
  await row.getByText(/may resume after restart/).waitFor();
  assert.doesNotMatch(
    await page.locator("#suggestions").innerText(),
    /stays off/,
  );
  await page.evaluate(() => (window.failDisconnect = false));
  const retry = button("Retry turning sharing off");
  await retry.and(page.locator(":focus")).waitFor();
  assert.equal((await broaden.count()) + (await enable.count()), 0);
  await retry.click();
  await enable.waitFor();
  const prior = await actions();
  await page.getByTestId("mode-local").click();
  assert.match(await scope.innerText(), /Facts are off/);
  await ai.click();
  await ai.press("Enter");
  assert.deepEqual(await actions(), prior);
  await done();
  await page.reload();
  await mode.waitFor();
  const off = await session();
  assert(off.luna && !off.knowledge && !off.automaticKnowledge);
  await open();
  assert.equal(await status.innerText(), "Off by choice");
  assert.equal(await broaden.count(), 0);
  await enable.press("Enter");
  await disable.waitFor();
  await done();
  await page.evaluate(() => (window.badPack = true));
  await session();
  await open();
  await row
    .getByRole("alert")
    .filter({ hasText: /Duplicate fact IDs/ })
    .waitFor();
  await shot("folder-invalid");
  await button("Reconnect…").click();
  await row.getByText(/Reviewed facts · 3/).waitFor();
  await page.evaluate(() => (window.failDisconnect = true));
  await button("Disconnect folder").click();
  await row.getByText(/may resume after restart/).waitFor();
  await page.evaluate(() => (window.failDisconnect = false));
  await button("Disconnect folder").click();
  await button("Remember folder…").waitFor();
  await page.reload();
  await mode.waitFor();
}
