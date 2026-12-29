import { expect, test } from '../../fixtures';
import { App } from '../../pages/app';

test.describe('Portada', () => {
    test('lleva a crear cuenta, a entrar y a la documentación', async ({ page }) => {
        const landing = new App(page);

        for (const [link, heading] of [
            ['Empezar ahora', 'Crear tu cuenta'],
            ['Crear mi cuenta', 'Crear tu cuenta'],
            ['Iniciar sesión', 'Bienvenido de vuelta'],
            ['Ver docs', 'Documentación de Kore Rust'],
        ] as const) {
            await page.goto('/');
            await page.getByRole('main').getByRole('link', { name: link }).click();
            await expect(landing.title(heading)).toBeVisible();
        }
    });

    test('cuenta qué incluye y con qué toggle se enciende', async ({ page }) => {
        await page.goto('/');

        await expect(page.getByRole('heading', { name: 'Todo lo que necesitas' })).toBeVisible();
        await expect(page.getByRole('heading', { name: 'Webhooks' })).toBeVisible();
        await expect(page.getByText('WEBHOOKS_ENABLED')).toBeVisible();
    });

    test('los comandos de arranque se copian enteros', async ({ page, context }) => {
        await context.grantPermissions(['clipboard-read', 'clipboard-write']);
        await page.goto('/');
        await page.getByRole('button', { name: 'Copiar', exact: true }).click();

        await expect(page.getByRole('button', { name: 'Copiado' })).toBeVisible();
        expect(await page.evaluate(() => navigator.clipboard.readText())).toBe(await page.locator('pre').textContent());
    });

    test.describe('con sesión', () => {
        test.use({ role: 'member' });

        test('ofrece volver al panel', async ({ page }) => {
            await page.goto('/');
            await expect(page.getByRole('link', { name: 'Iniciar sesión' })).toHaveCount(0);

            await page.getByRole('banner').getByRole('link', { name: 'Ir al panel' }).click();
            await expect(page).toHaveURL(/\/dashboard$/);
        });
    });
});

test('/up responde 200', async ({ request }) => {
    expect((await request.get('/up')).status()).toBe(200);
});

test('una dirección que no existe enseña el error y cómo volver', async ({ page, errors }) => {
    errors.allow(/404/);

    const response = await page.goto('/no-existe');

    expect(response?.status()).toBe(404);
    await expect(page.getByRole('heading', { name: 'Esta página no existe.' })).toBeVisible();
    await expect(page.getByRole('link', { name: 'Volver al inicio' })).toBeVisible();
});
