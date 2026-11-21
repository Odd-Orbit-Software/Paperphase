import { defineConfig } from '@playwright/test';
const port=Number(process.env.PAPERPHASE_TEST_PORT??8097);

export default defineConfig({
  testDir: './tests',
  workers: 1,
  fullyParallel: false,
  timeout: 30_000,
  use: { baseURL: `http://127.0.0.1:${port}`, viewport: { width: 1480, height: 1000 }, trace: 'retain-on-failure' },
  webServer: { command: 'node tests/server.mjs', url: `http://127.0.0.1:${port}/api/state`, reuseExistingServer: false, timeout: 180_000 },
});
