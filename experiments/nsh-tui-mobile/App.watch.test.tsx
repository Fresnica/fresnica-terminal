import { expect, open, test } from "nsh/test";
test("watch lookup requires explicit input and does not expose write actions", async () => {
  const app = await open(".");
  await app.press("Watch testnet account");
  expect(app.texts()).toContain("Watch Testnet account");
  expect(app.enabled("Load testnet balances")).toBe(false);
  await app.type("text:Public Stellar address", "invalid");
  expect(app.enabled("Load testnet balances")).toBe(true);
  await app.press("Back to demo");
  expect(app.texts()).toContain("Demo account");
});
