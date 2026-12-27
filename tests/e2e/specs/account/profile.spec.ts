import { expect, test } from '../../fixtures';
import { App, expectFieldError } from '../../pages/app';
import { LoginPage } from '../../pages/auth';
import { STRONG_PASSWORD, uniqueEmail, uniqueName } from '../../support/data';
import { DEFAULT_PASSWORD, SEEDED_USERS } from '../../support/users';

test.describe('Mi perfil', () => {
    test('cambiar el nombre se ve en el menú', async ({ page, harness }) => {
        const { email } = await harness.createUser();
        const app = new App(page);
        const name = uniqueName('Renombrada');

        await harness.loginAs(email);
        await page.goto('/user/profile');
        await page.getByLabel('Nombre completo').fill(name);
        await page.getByRole('button', { name: 'Guardar', exact: true }).click();

        await expect(app.toast('Perfil actualizado.')).toBeVisible();
        await expect(page.getByRole('complementary').getByRole('paragraph').filter({ hasText: name })).toBeVisible();
    });

    test('cambiar el correo obliga a verificarlo otra vez', async ({ page, harness }) => {
        const { email } = await harness.createUser();
        const changed = uniqueEmail('cambiado');

        await harness.loginAs(email);
        await page.goto('/user/profile');
        await page.getByLabel('Correo electrónico').fill(changed);
        await page.getByRole('button', { name: 'Guardar', exact: true }).click();
        await expect(new App(page).toast('Perfil actualizado.')).toBeVisible();

        await page.goto('/dashboard');
        await expect(page).toHaveURL(/\/email\/verify$/);

        const { links } = await harness.mailTo(changed);
        await page.goto(links.find((link) => link.includes('/email/verify/')) ?? '');
        await expect(page).toHaveURL(/\/dashboard/);
    });

    test('no se puede tomar el correo de otra cuenta', async ({ page, harness }) => {
        const { email } = await harness.createUser();

        await harness.loginAs(email);
        await page.goto('/user/profile');
        await page.getByLabel('Correo electrónico').fill(SEEDED_USERS.member.email);
        await page.getByRole('button', { name: 'Guardar', exact: true }).click();

        await expectFieldError(page, 'Correo electrónico');
    });

    test('cambiar la contraseña cierra las otras sesiones', async ({ page, harness, asGuest }) => {
        const { email } = await harness.createUser();
        const elsewhere = new LoginPage(asGuest);

        await elsewhere.goto();
        await elsewhere.login(email, DEFAULT_PASSWORD);
        await expect(asGuest).toHaveURL(/\/dashboard$/);

        await harness.loginAs(email);
        await page.goto('/user/profile');
        await page.getByLabel('Contraseña actual').fill('incorrecta');
        await page.getByLabel('Nueva contraseña').fill(STRONG_PASSWORD);
        await page.getByLabel('Confirmar contraseña').fill(STRONG_PASSWORD);
        await page.getByRole('button', { name: 'Cambiar contraseña' }).click();
        await expectFieldError(page, 'Contraseña actual');

        await page.getByLabel('Contraseña actual').fill(DEFAULT_PASSWORD);
        await page.getByLabel('Nueva contraseña').fill(STRONG_PASSWORD);
        await page.getByLabel('Confirmar contraseña').fill(STRONG_PASSWORD);
        await page.getByRole('button', { name: 'Cambiar contraseña' }).click();
        await expect(new App(page).toast('Contraseña actualizada.')).toBeVisible();

        await asGuest.goto('/dashboard');
        await expect(asGuest).toHaveURL(/\/login$/);
        await elsewhere.login(email, STRONG_PASSWORD);
        await expect(asGuest).toHaveURL(/\/dashboard$/);
    });
});
