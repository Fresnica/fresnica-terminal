import { expect, open, test } from "nsh/test";
test("native TUI paints all responsive viewports and keeps tabs reachable", async () => {
  for (const width of [320, 375, 414, 768]) {
    const app = await open(".", { width, height: 640 });
    const cells = await app.screenshot(`tui-home-${width}.cells.json`);
    expect(cells.length > 0).toBe(true);
    await app.press("Settings");
    expect(app.texts()).toContain("Not connected — this is a UI experiment.");
    await app.press("Home");
    expect(app.texts()).toContain("Native balance");
  }
});
