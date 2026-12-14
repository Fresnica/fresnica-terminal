import { expect, open, test } from "nsh/test";
test("a narrow Android and wide iOS viewport render without a second UI implementation", async () => {
  for (const [width, platform] of [[320, "android"], [375, "ios"], [414, "android"], [768, "ios"]] as const) {
    const app = await open(".", { width, height: 844, platform });
    expect(app.texts()).toContain("Fresnica");
    expect(app.texts()).toContain("Demo account");
    await app.press("Activity");
    expect(app.texts()).toContain("Not connected — this is a UI experiment.");
  }
});
