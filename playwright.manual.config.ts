import { defineConfig, devices } from '@playwright/test';
import { server } from './tests/e2e/support/env';

/** El manual de usuario. Se lanza con `npm run manual`. Ver `docs/manual/README.md`. */
export default defineConfig({
    testDir: './tests/e2e/manual',
    testMatch: '*.guide.ts',
    outputDir: './tests/e2e/results',
    // Las capturas cuentan una historia: dos guías a la vez se cruzarían en los listados.
    workers: 1,
    forbidOnly: Boolean(process.env.CI),
    timeout: 5 * 60_000,
    expect: { timeout: 15_000 },
    reporter: 'list',
    use: {
        ...devices['Desktop Chrome'],
        viewport: { width: 1280, height: 800 },
        deviceScaleFactor: 2,
        colorScheme: 'light',
        baseURL: server.url,
        locale: 'es-MX',
        timezoneId: 'UTC',
        actionTimeout: 15_000,
        trace: 'retain-on-failure',
    },
    webServer: server.playwright,
});
