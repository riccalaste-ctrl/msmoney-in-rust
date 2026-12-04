import { expect, test, type Page } from "@playwright/test";

import { screenStories } from "./stories";

const INTERACTIVE = new Set([
  "button",
  "link",
  "textbox",
  "searchbox",
  "combobox",
  "listbox",
  "checkbox",
  "radio",
  "switch",
  "menuitem",
  "menuitemcheckbox",
  "menuitemradio",
  "tab",
  "slider",
  "spinbutton",
]);

async function openStory(page: Page, story: string) {
  await page.clock.install({ time: new Date("2026-12-03T12:00:00Z") });
  await page.goto(`/?mode=preview&story=${story}&theme=light&density=comfortable`);
  await page.locator("#ladle-root [data-theme]").first().waitFor({ state: "visible" });
  await expect(page.locator("vite-error-overlay")).toHaveCount(0);
  await page.evaluate(async () => {
    await document.fonts.ready;
  });
  await page.waitForTimeout(250);
}

for (const story of screenStories) {
  test(`M5-04: ${story} espone landmark, titoli e nomi accessibili`, async ({ page }) => {
    test.setTimeout(60_000);
    await openStory(page, story);

    await expect(page.locator("main")).toHaveCount(1);
    await expect(page.getByRole("heading", { level: 1 })).toHaveCount(1);

    const headings = await page
      .locator("h1, h2, h3, h4, h5, h6")
      .evaluateAll((elements) =>
        elements.map((element) => ({ level: Number(element.tagName.slice(1)), text: element.textContent?.trim() ?? "" })),
      );
    const empty = headings.filter((heading) => heading.text === "");
    expect(empty, "titoli vuoti").toEqual([]);
    for (let index = 1; index < headings.length; index += 1) {
      expect(
        headings[index]!.level,
        `salto di livello: «${headings[index - 1]!.text}» (h${headings[index - 1]!.level}) → «${headings[index]!.text}» (h${headings[index]!.level})`,
      ).toBeLessThanOrEqual(headings[index - 1]!.level + 1);
    }

    const navLabels = await page
      .locator("nav")
      .evaluateAll((elements) => elements.map((element) => element.getAttribute("aria-label")?.trim() ?? ""));
    expect(navLabels.every((label) => label !== ""), `nav senza nome: ${navLabels.join(", ")}`).toBe(true);

    const client = await page.context().newCDPSession(page);
    await client.send("Accessibility.enable");
    const tree = (await client.send("Accessibility.getFullAXTree")) as {
      nodes: { ignored?: boolean; role?: { value?: string }; name?: { value?: string } }[];
    };
    const unnamed = tree.nodes
      .filter((node) => !node.ignored)
      .filter((node) => INTERACTIVE.has(node.role?.value ?? ""))
      .filter((node) => (node.name?.value ?? "").trim() === "")
      .map((node) => node.role?.value ?? "sconosciuto");
    expect(unnamed, `controlli senza nome nell'albero accessibile: ${unnamed.join(", ")}`).toEqual([]);
    await client.detach();
  });
}
