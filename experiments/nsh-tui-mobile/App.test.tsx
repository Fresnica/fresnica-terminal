import { expect, open, test } from "nsh/test";
test("home renders a clearly labeled synthetic wallet and hides all amounts", async () => {
  const app = await open(".");
  expect(app.texts()).toContain("Demo account");
  expect(app.texts()).toContain("1,250.00 XLM");
  expect(app.texts()).toContain("320.00");
  await app.press("Hide balances");
  expect(app.texts()).toContain("•••• XLM");
  expect(app.texts()).not.toContain("320.00");
  await app.press("Show balances");
  expect(app.texts()).toContain("1,250.00 XLM");
});
test("theme and navigation remain in the same native tree", async () => {
  const app = await open(".");
  await app.press("Dark theme");
  expect(app.texts()).toContain("Light theme");
  await app.press("Activity");
  expect(app.texts()).toContain("Not connected — this is a UI experiment.");
  await app.press("Home");
  expect(app.texts()).toContain("Native balance");
});
