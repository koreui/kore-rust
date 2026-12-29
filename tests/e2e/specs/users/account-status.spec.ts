import { expect, test } from '../../fixtures';
import { LoginPage } from '../../pages/auth';
import { UserFormPage } from '../../pages/users';
import { DEFAULT_PASSWORD } from '../../support/users';

test.describe('Usuarios · estado de la cuenta', () => {
    test.use({ role: 'superadmin' });

    test('suspender expulsa a la cuenta y activarla le devuelve el acceso', async ({ page, harness, asGuest }) => {
        const { id, email } = await harness.createUser();
        const form = new UserFormPage(page);
        const login = new LoginPage(asGuest);
        const explanation = login.notice('Tu cuenta está suspendida. Ponte en contacto con el administrador.');

        await login.goto();
        await login.login(email, DEFAULT_PASSWORD);
        await expect(asGuest).toHaveURL(/\/dashboard$/);

        await form.gotoEdit(id);
        await expect(form.status('Activa')).toBeVisible();
        await form.suspend.click();
        await expect(form.toast('La cuenta quedó suspendida.')).toBeVisible();
        await expect(form.status('Suspendida')).toBeVisible();

        // La sesión abierta se cierra en la siguiente petición, también si navega sin recargar...
        await login.menuItem('Mi perfil').click();
        await login.menuItem('Dashboard').click();
        await expect(login.heading).toBeVisible();
        await expect(explanation).toBeVisible();

        // ...y volver a entrar tampoco sirve.
        // La explicación ya estaba en pantalla: hay que esperar a que esta entrada termine en el login.
        const rejected = asGuest.waitForResponse(
            (response) => response.request().method() === 'GET' && new URL(response.url()).pathname === '/login',
        );
        await login.login(email, DEFAULT_PASSWORD);
        await rejected;
        await expect(explanation).toBeVisible();
        await expect(asGuest).toHaveURL(/\/login$/);

        await form.activate.click();
        await expect(form.toast('La cuenta ya puede entrar.')).toBeVisible();
        await expect(form.status('Activa')).toBeVisible();
        await login.login(email, DEFAULT_PASSWORD);
        await expect(asGuest).toHaveURL(/\/dashboard$/);
    });

    test('nadie cambia el estado de su propia cuenta', async ({ page, harness }) => {
        const { id, email } = await harness.createUser({ role: 'Administrador' });
        const form = new UserFormPage(page);

        await harness.loginAs(email);
        await form.gotoEdit(id);

        await expect(page.getByText('No puedes cambiar el estado de tu propia cuenta.')).toBeVisible();
        await expect(form.suspend).toHaveCount(0);
    });
});
