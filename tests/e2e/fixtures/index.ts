import { type Browser, type BrowserContextOptions, expect, type Page, test as base } from '@playwright/test';
import { uniqueIp } from '../support/data';
import { type Role, SEEDED_USERS } from '../support/users';
import { ErrorGuard } from './error-guard';
import { Harness } from './harness';

interface Options {
    /** Con qué cuenta sembrada llega `page`. Sin ella, llega sin sesión. */
    role: Role | null;
}

interface Fixtures {
    /** Montado siempre, lo pida el test o no. */
    errors: ErrorGuard;
    harness: Harness;
    /** Otra sesión a la vez que `page`, con su propio navegador limpio. */
    asSuperadmin: Page;
    asViewer: Page;
    asGuest: Page;
}

type UseSession = (page: Page) => Promise<void>;

async function withSession(
    browser: Browser,
    options: BrowserContextOptions,
    errors: ErrorGuard,
    role: Role | null,
    use: UseSession,
) {
    const context = await browser.newContext({ ...options, extraHTTPHeaders: { 'x-forwarded-for': uniqueIp() } });
    const page = await context.newPage();
    errors.watch(page);

    if (role) {
        await new Harness(page.request).loginAs(SEEDED_USERS[role].email);
    }

    await use(page);
    await context.close();
}

/** La base de todos los specs: importa `test` y `expect` de aquí, no de `@playwright/test`. */
export const test = base.extend<Options & Fixtures>({
    role: [null, { option: true }],

    // Playwright exige desestructurar el primer argumento, aunque no se use nada de él...
    // eslint-disable-next-line no-empty-pattern
    extraHTTPHeaders: async ({}, use) => use({ 'x-forwarded-for': uniqueIp() }),

    // Cada test abre su propia sesión: compartirla haría que dos en paralelo se robaran los avisos flash...
    page: async ({ page, role }, use) => {
        if (role) {
            await new Harness(page.request).loginAs(SEEDED_USERS[role].email);
        }

        await use(page);
    },

    errors: [
        async ({ page }, use, testInfo) => {
            const guard = new ErrorGuard();
            guard.watch(page);

            await use(guard);

            // Si el test ya falló, su error es el que importa...
            if (testInfo.status === testInfo.expectedStatus) {
                expect(guard.unexpected(), 'Errores que la pantalla no enseñó').toEqual([]);
            }
        },
        { auto: true },
    ],

    harness: async ({ page, request }, use) => use(new Harness(page.request, request)),

    asSuperadmin: async ({ browser, contextOptions, baseURL, errors }, use) =>
        withSession(browser, { ...contextOptions, baseURL }, errors, 'superadmin', use),
    asViewer: async ({ browser, contextOptions, baseURL, errors }, use) =>
        withSession(browser, { ...contextOptions, baseURL }, errors, 'viewer', use),
    asGuest: async ({ browser, contextOptions, baseURL, errors }, use) =>
        withSession(browser, { ...contextOptions, baseURL }, errors, null, use),
});

export { expect };
