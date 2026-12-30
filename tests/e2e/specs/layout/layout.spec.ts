import { expect, test } from '../../fixtures';
import { App } from '../../pages/app';

test('las pantallas de acceso llevan al inicio y dejan cambiar el tema', async ({ page }) => {
    const dark = page.getByRole('radio', { name: 'Oscuro' });

    await page.goto('/login');
    await dark.click();
    await expect(dark).toBeChecked();

    await page.getByRole('banner').getByRole('link', { name: 'Kore' }).click();
    await expect(page).toHaveURL(/:\d+\/$/);
    // El tema es del navegador, no de la pantalla...
    await expect(dark).toBeChecked();
});

test.describe('Marco de la aplicación', () => {
    test.use({ role: 'viewer' });

    test('el tema elegido se conserva al volver', async ({ page }) => {
        const scheme = () => page.evaluate(() => getComputedStyle(document.documentElement).colorScheme);
        const dark = page.getByRole('radio', { name: 'Oscuro' });

        await page.goto('/dashboard');
        await dark.click();
        await expect.poll(scheme).toBe('dark');

        await page.reload();
        await expect(dark).toBeChecked();
        expect(await scheme()).toBe('dark');
    });

    test('el buscador sólo ofrece las pantallas a las que se puede ir', async ({ page }) => {
        await page.goto('/dashboard');

        // El atajo no existe hasta que Vue monta la página, y la navegación inicial de Inertia, que llega
        // después, cierra lo que ya esté abierto. Repetirlo con el buscador a la vista lo cerraría...
        const search = page.getByRole('dialog', { name: 'Búsqueda rápida' });
        await expect(async () => {
            if (!(await search.isVisible())) {
                await page.keyboard.press('ControlOrMeta+k');
            }

            await search.getByRole('combobox').fill('ajustes', { timeout: 1_000 });
            await expect(search.getByText('Sin resultados para «ajustes»').first()).toBeVisible({ timeout: 1_000 });
        }).toPass({ timeout: 15_000 });

        await search.getByRole('combobox').fill('usu');
        await page.keyboard.press('Enter');
        await expect(page).toHaveURL(/\/users$/);
        await expect(search).toBeHidden();
    });

    test('el menú contraído se queda así', async ({ page }) => {
        const collapse = page.getByRole('button', { name: 'Alternar navegación' });

        await page.goto('/dashboard');
        await collapse.click();
        await page.reload();

        await expect(collapse).toHaveAttribute('aria-expanded', 'false');
        await expect(new App(page).menuItem('Usuarios')).toBeVisible();
    });

    test('en un teléfono el menú se abre, navega y se cierra', async ({ page }) => {
        const app = new App(page);

        await page.setViewportSize({ width: 390, height: 844 });
        await page.goto('/dashboard');
        // Cerrado queda fuera de la pantalla, no oculto.
        await expect(app.navigation).not.toBeInViewport();

        await page.getByRole('button', { name: 'Alternar navegación' }).click();
        await app.menuItem('Usuarios').click();

        await expect(app.title('Usuarios')).toBeVisible();
        await expect(app.navigation).not.toBeInViewport();
    });
});
