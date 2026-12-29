import { expect, test } from '../../fixtures';
import { App } from '../../pages/app';
import { SEEDED_USERS } from '../../support/users';

test.describe('Dashboard · member', () => {
    test.use({ role: 'member' });

    test('saluda por su nombre y no ofrece Usuarios', async ({ page }) => {
        await page.goto('/dashboard');

        await expect(page.getByText(`Hola, ${SEEDED_USERS.member.name}`)).toBeVisible();
        await expect(new App(page).menuItem('Usuarios')).toHaveCount(0);
        await expect(page.getByRole('link', { name: /^Gestionar usuarios/ })).toHaveCount(0);
    });

    test('la tarjeta de documentación abre el visor', async ({ page }) => {
        await page.goto('/dashboard');
        await page
            .getByRole('main')
            .getByRole('link', { name: /^Documentación/ })
            .click();

        await expect(page).toHaveURL(/\/docs$/);
    });
});

test.describe('Dashboard · viewer', () => {
    test.use({ role: 'viewer' });

    test('con users.view llega al listado desde el menú y desde la tarjeta', async ({ page }) => {
        await page.goto('/dashboard');
        await expect(page.getByRole('link', { name: /^Gestionar usuarios/ })).toBeVisible();

        await new App(page).menuItem('Usuarios').click();
        await expect(page).toHaveURL(/\/users$/);

        await page.goto('/dashboard');
        await page.getByRole('link', { name: /^Gestionar usuarios/ }).click();
        await expect(page).toHaveURL(/\/users$/);
    });
});
