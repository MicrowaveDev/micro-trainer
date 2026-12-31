import assert from "node:assert/strict";

export async function checkSettings({
  page,
  button,
  expand,
  shot,
  fits,
  accept,
}) {
  const tip = page.getByRole("tooltip");
  const terms = button("Terms of Use");
  const press = (key) => page.keyboard.press(key);
  async function visible(control) {
    const bounds = await control.evaluate((el) => {
      const r = el.getBoundingClientRect();
      const clip = el.closest("dialog,.settings").getBoundingClientRect();
      return (
        r.left >= clip.left &&
        r.right <= clip.right &&
        r.top >= clip.top &&
        r.bottom <= clip.bottom &&
        [r.top + 3, r.bottom - 3].every((y) =>
          el.contains(document.elementFromPoint(r.left + r.width / 2, y)),
        )
      );
    });
    assert(bounds, await control.innerText());
  }
  async function pick(label, name) {
    await button(label).click();
    await page
      .getByRole("dialog")
      .getByRole("button", { name, exact: true })
      .click();
  }
  for (const width of [360, 440])
    for (const theme of ["light", "dark"]) {
      await page.setViewportSize({ width, height: width === 360 ? 460 : 540 });
      await page.evaluate((theme) => {
        location.hash = "";
        localStorage.clear();
        localStorage.theme = theme;
      }, theme);
      await page.reload();
      const capture = async (name) => {
        await fits();
        await shot("settings-" + width + "-" + theme + "-" + name);
      };
      for (const accepted of [false, true]) {
        if (accepted) await accept();
        await button("Settings").click();
        const copy = page.locator(".terms-copy");
        for (const reopen of [false, true]) {
          await terms.click();
          await visible(page.locator("#terms-title"));
          await visible(button("Close"));
          assert.equal(await copy.evaluate((el) => el.scrollTop), 0);
          if (accepted) await visible(button("Withdraw acceptance"));
          if (reopen) {
            await copy.evaluate((el) => el.style.removeProperty("max-height"));
            await capture(accepted ? "accepted" : "unaccepted");
          } else {
            // Simulate longer wrapped lines even where the entire document fits.
            assert(
              await copy.evaluate((el) => {
                el.style.maxHeight = "170px";
                el.scrollTop = el.scrollHeight;
                return el.scrollTop > 0;
              }),
            );
          }
          if (reopen) await button("Close").click();
          else await press("Escape");
          await terms.and(page.locator(":focus")).waitFor();
          assert.equal(
            await page.evaluate(() => !!localStorage.termsVersion),
            accepted,
          );
        }
        if (!accepted) await button("Done").click();
      }
      await button("Keyboard shortcuts").click();
      await capture("shortcuts");
      await press("Escape");
      await expand("audio");
      await page.getByText("Find older recordings").click();
      assert.equal(await page.locator("#audio code").count(), 2);
      await capture("older");
      await page.getByText("Find older recordings").click();
      for (const [mode, scope, name] of [
        ["Demo · Synthetic audio", /demo audio only/, "demo"],
        ["WAV replay", /Requires Call.wav and Mic.wav/, "wav"],
        ["Type questions", /No recording/, "typed"],
        ["Listen to the call", /all system sound/, "call"],
      ]) {
        await pick("Audio input", mode);
        assert.match(await page.locator("#audio").innerText(), scope);
        await capture(name);
      }
      await expand("library");
      for (const [source, name] of [
        ["Sample library", "sample"],
        ["Record only", "record"],
        ["Local JSON", "json"],
        ["Ask GPT directly", "direct"],
        ["Memora · browse only", "browse"],
        ["Memora · search", "search"],
      ]) {
        await pick("Library source", source);
        if (name === "json")
          await page.getByText("JSON format example").click();
        if (name === "direct")
          assert.match(
            await page.locator("#library").innerText(),
            /Call questions and typed text/,
          );
        await capture(name);
        if (name === "search" || name === "browse")
          await visible(button("Load library"));
      }
      const token = button("Search bearer details");
      await page.locator("[name=token]").fill("synthetic-token");
      await visible(token);
      await token.click();
      assert.equal(
        await token.getAttribute("aria-describedby"),
        await tip.getAttribute("id"),
      );
      assert(
        await token.evaluate(
          (el) =>
            el.offsetWidth >= 24 &&
            el.offsetHeight >= 24 &&
            !el.parentElement.closest("button,summary,label"),
        ),
      );
      assert.doesNotMatch(await tip.innerText(), /synthetic-token/);
      await page.mouse.move(1, 1);
      assert(await tip.isVisible());
      await button("Library source").click();
      assert.equal(await tip.count(), 0);
      await press("Escape");
      await expand("assistance");
      const translation = page.getByRole("switch", {
        name: "Translate answers",
      });
      const help = button("Translation details");
      await help.hover();
      await tip.hover();
      assert(await tip.isVisible());
      await help.click();
      assert.equal(await translation.isChecked(), false);
      await page.locator("h1").click();
      await tip.waitFor({ state: "hidden" });
      await help.focus();
      await tip.waitFor();
      await press("Tab");
      assert.equal(await tip.count(), 0);
      for (const control of await page.getByRole("switch").all())
        await control.click();
      await capture("tools");
      await visible(page.locator("#assistance .session-key input"));
      await page.getByText(/Local Ollama · Disable/).click();
      await capture("ollama");
      await help.click();
      await button("Answer styles details").focus();
      assert.equal(await tip.count(), 1);
      assert.match(await tip.innerText(), /rewrites/);
      // Constrain the scroll area so the anchor can move completely out of view.
      const panel = page.locator(".settings");
      await panel.evaluate((el) => {
        el.style.maxHeight = "170px";
        el.scrollTop = 0;
      });
      await tip.waitFor({ state: "hidden" });
      await panel.evaluate((el) => el.style.removeProperty("max-height"));
      await help.click();
      await expand("appearance");
      assert.equal(await tip.count(), 0);
      await capture("appearance");
      await expand("audio");
      await button("Recording folder details").click();
      await tip.waitFor();
      await press("Escape");
      assert.equal(await tip.count(), 0);
      await press("Escape");
      await button("Settings").waitFor();
      assert(
        !(await page.evaluate(() =>
          window.commands.some((c) =>
            ["load", "start", "install_speech"].includes(c),
          ),
        )),
      );
    }
}
