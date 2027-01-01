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
  // Simulate an upgrade with a remembered scoped approval.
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
  await page.getByText(/Select AI-assisted again/).waitFor();
  assert.equal(await ai.getAttribute("aria-pressed"), "true");
  if (page.viewportSize().width === 360) await ai.click();
  else await ai.press("Enter");
  await row.getByText("Automatic").waitFor();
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
  await button("Retry turning sharing off").click();
  await enable.waitFor();
  await page.getByTestId("mode-local").click();
  await ai.click();
  await done();
  await page.reload();
  await mode.waitFor();
  const off = await session();
  assert(off.luna && !off.knowledge && !off.automaticKnowledge);
  await open();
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
