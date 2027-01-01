import assert from "node:assert/strict";

export async function checkKnowledgeFolder({
  page,
  shot,
  button,
  toggle,
  done,
}) {
  const mode = page.getByTestId("selection-mode");
  const on = mode.filter({ hasText: "Pack on" });
  const off = mode.filter({ hasText: "Pack off" });
  const row = page.locator("#knowledge");
  const open = async () => {
    await mode.click();
    await row.locator("summary").click();
  };
  const allow = button("Allow for this topic");
  const revoke = button("Turn sharing off");
  await open();
  await button("Remember folder…").click();
  await allow.waitFor();
  assert.match(
    await row.innerText(),
    /current, new and edited JSON facts qualify regardless of tags.*Sharing resumes after restart/s,
  );
  await shot("folder-approval");
  await allow.click();
  await revoke.waitFor();
  for (const value of ["bad", "cancel"]) {
    await page.evaluate((v) => (window.packResult = v), value);
    await button("Reconnect…").click();
    await revoke.waitFor();
  }
  await page.reload();
  await on.waitFor();
  await toggle.click();
  await button("Stop").waitFor();
  assert.equal(
    await page.evaluate(() => window.starts.at(-1).knowledge),
    "fresh-token",
  );
  await toggle.click();
  await on.waitFor();
  await open();
  await revoke.click();
  await allow.waitFor();
  await page.reload();
  await off.waitFor();
  await open();
  await allow.click();
  await revoke.waitFor();
  await page.getByTestId("mode-local").click();
  await page.getByTestId("mode-assisted").click();
  await done();
  await off.waitFor();
  await page.reload();
  await off.waitFor();
  await open();
  await allow.click();
  await revoke.waitFor();
  await done();
  await page.evaluate(() => (window.badPack = true));
  await toggle.click();
  await off.waitFor();
  await open();
  await row.getByRole("alert").waitFor();
  await page.waitForFunction(
    () => document.querySelectorAll("[role=alert]").length === 1,
  );
  await shot("folder-invalid");
  await button("Reconnect…").click();
  await allow.waitFor();
  await allow.click();
  await revoke.waitFor();
  await page.evaluate(() => (window.failDisconnect = true));
  await button("Disconnect folder").click();
  await row.getByText(/may resume after restart/).waitFor();
  await allow.waitFor();
  await page.evaluate(() => (window.failDisconnect = false));
  await button("Disconnect folder").click();
  await button("Remember folder…").waitFor();
  await page.reload();
  await mode.filter({ hasText: /Local \+ AI-assisted\s*$/ }).waitFor();
}
