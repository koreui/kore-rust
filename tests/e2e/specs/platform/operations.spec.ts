import { expect, test } from '../../fixtures';
import { App } from '../../pages/app';

test.describe('Operación', () => {
    test.use({ role: 'superadmin' });

    test('«Comprobar ahora» repite las comprobaciones de salud', async ({ page }) => {
        const app = new App(page);

        await page.goto('/dashboard');
        await app.menuItem('Salud del sistema').click();
        await expect(app.title('Salud del sistema')).toBeVisible();

        await page.getByRole('link', { name: 'Comprobar ahora' }).click();

        await expect(page.getByText('Última comprobación:')).toBeVisible();
        await expect(page.getByRole('listitem').filter({ hasText: 'Base de datos' })).toContainText('Correcto');
    });

    test('la referencia de la API describe cada operación y se descarga', async ({ page }) => {
        await page.goto('/api/docs');

        const operation = page.getByRole('group').filter({ hasText: '/auth/me' }).first();
        await operation.locator('summary').first().click();
        await expect(operation.getByRole('heading', { name: 'Respuestas' })).toBeVisible();

        const document = page.getByRole('link', { name: 'Descargar OpenAPI' });
        const response = await page.request.get((await document.getAttribute('href')) ?? '');
        expect(response.status()).toBe(200);
        expect(await response.json()).toHaveProperty('openapi');
    });
});

test('la API acepta la sesión del navegador y rechaza a quien no la tiene', async ({ asViewer, asGuest }) => {
    // Desde la página, como lo haría la propia interfaz...
    const status = (path: string) =>
        fetch(path, { headers: { accept: 'application/json' } }).then(({ status }) => status);

    await asViewer.goto('/dashboard');
    expect(await asViewer.evaluate(status, '/api/v1/auth/me')).toBe(200);

    expect((await asGuest.request.get('/api/v1/auth/me')).status()).toBe(401);
});
