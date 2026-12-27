import { defineConfig, devices } from '@playwright/test';
import { server } from './tests/e2e/support/env';

const isCI = Boolean(process.env.CI);

/** Se lanza con `npm run e2e`, que carga `.env.e2e`, compila y siembra. Ver `docs/modules/e2e.md`. */
export default defineConfig({
    testDir: './tests/e2e/specs',
    outputDir: './tests/e2e/results',
    fullyParallel: true,
    forbidOnly: isCI,
    retries: isCI ? 1 : 0,
    workers: isCI ? 2 : undefined,
    timeout: 30_000,
    expect: { timeout: 7_500 },
    reporter: [['list'], ['html', { outputFolder: './tests/e2e/report', open: 'never' }]],
    use: {
        ...devices['Desktop Chrome'],
        baseURL: server.url,
        locale: 'es-MX',
        timezoneId: 'UTC',
        actionTimeout: 10_000,
        navigationTimeout: 15_000,
        trace: isCI ? 'on-first-retry' : 'retain-on-failure',
        screenshot: 'only-on-failure',
    },
    webServer: server.playwright,
});
