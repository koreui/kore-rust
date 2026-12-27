import { expect, test } from '../../fixtures';
import { App } from '../../pages/app';

test('las pantallas de acceso llevan al inicio y dejan cambiar el tema', async ({ page }) => {
    const dark = page.getByRole('button', { name: 'Oscuro' });

    await page.goto('/login');
    await dark.click();
    await expect(dark).toHaveAttribute('aria-pressed', 'true');

    await page.getByRole('banner').getByRole('link', { name: 'Kore' }).click();
    await expect(page).toHaveURL(/:\d+\/$/);
    // El tema es del navegador, no de la pantalla...
    await expect(dark).toHaveAttribute('aria-pressed', 'true');
});

test.describe('Marco de la aplicación', () => {
    test.use({ role: 'viewer' });

    test('el tema elegido se conserva al volver', async ({ page }) => {
        const scheme = () => page.evaluate(() => getComputedStyle(document.documentElement).colorScheme);
        const dark = page.getByRole('button', { name: 'Oscuro' });

        await page.goto('/dashboard');
        await dark.click();
        await expect.poll(scheme).toBe('dark');

        await page.reload();
        await expect(dark).toHaveAttribute('aria-pressed', 'true');
        expect(await scheme()).toBe('dark');
    });

    test('el buscador sólo ofrece las pantallas a las que se puede ir', async ({ page }) => {
        await page.goto('/dashboard');

        // El atajo no existe hasta que React monta la página, y eso puede ser después de cargarla.
        const search = page.getByRole('dialog', { name: 'Buscar...' });
        await expect(async () => {
            await page.keyboard.press('ControlOrMeta+k');
            await expect(search).toBeVisible({ timeout: 500 });
        }).toPass();

        await search.getByRole('textbox').fill('ajustes');
        await expect(search.getByText('No hay resultados.')).toBeVisible();

        await search.getByRole('textbox').fill('usu');
        await page.keyboard.press('Enter');
        await expect(page).toHaveURL(/\/users$/);
        await expect(search).toBeHidden();
    });

    test('el menú contraído se queda así', async ({ page }) => {
        const collapse = page.getByRole('button', { name: 'Contraer menú' });

        await page.goto('/dashboard');
        await collapse.click();
        await page.reload();

        await expect(collapse).toHaveAttribute('aria-pressed', 'true');
        await expect(new App(page).menuItem('Usuarios')).toBeVisible();
    });

    test('en un teléfono el menú se abre, navega y se cierra', async ({ page }) => {
        const app = new App(page);

        await page.setViewportSize({ width: 390, height: 844 });
        await page.goto('/dashboard');
        await expect(app.menuItem('Usuarios')).toBeHidden();

        await page.getByRole('button', { name: 'Abrir menú' }).click();
        await app.menuItem('Usuarios').click();

        await expect(app.title('Usuarios')).toBeVisible();
        await expect(app.navigation).toBeHidden();
    });
});
