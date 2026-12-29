import { testConfig } from "./test-access";
import { defineConfig } from "@playwright/test";

const baseURL = "http://127.0.0.1:3199";

export default defineConfig({
  testMatch: "tasks.spec.ts",
  workers: 1,
  use: {
    baseURL,
    launchOptions: { executablePath: process.env.CHROMIUM_PATH },
  },
  webServer: {
    command: "cd .. && api/target/debug/tody",
    env: {
      TODY_ACCESS: testConfig(),
      TODY_DOCS: "true",
      TODY_ADDR: "127.0.0.1:3199",
      TODY_DB: "frontend/test-results/browser.sqlite3",
    },
    url: baseURL,
    reuseExistingServer: false,
  },
});
