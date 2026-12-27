import { expect, test } from '../../fixtures';
import { expectFieldError } from '../../pages/app';
import { LoginPage } from '../../pages/auth';
import { UserFormPage, UsersPage } from '../../pages/users';
import { STRONG_PASSWORD, uniqueEmail, uniqueName } from '../../support/data';
import { SEEDED_USERS } from '../../support/users';

test.describe('Usuarios · crear', () => {
    test.use({ role: 'superadmin' });

    test('la cuenta nueva sale en la tabla y puede entrar', async ({ page, asGuest }) => {
        const form = new UserFormPage(page);
        const users = new UsersPage(page);
        const name = uniqueName('Creada');
        const email = uniqueEmail('creada');

        await form.gotoCreate();
        await form.fill({ name, email, password: STRONG_PASSWORD, role: 'Administrador' });
        await form.save();

        await expect(users.toast('Usuario creado.')).toBeVisible();
        await expect(page).toHaveURL(/\/users$/);
        await users.find(email);
        await expect(users.row(email)).toContainText(name);
        await expect(users.row(email)).toContainText('Administrador');

        const login = new LoginPage(asGuest);
        await login.goto();
        await login.login(email, STRONG_PASSWORD);
        await expect(asGuest).toHaveURL(/\/dashboard$/);
    });

    test('el servidor valida cada campo', async ({ page }) => {
        const form = new UserFormPage(page);

        await form.gotoCreate();
        // Los campos son `required`: sin esto el navegador no llega a enviar nada...
        await page.locator('form').evaluate((element: HTMLFormElement) => (element.noValidate = true));
        await form.save();

        for (const label of ['Nombre', 'Correo electrónico', 'Contraseña']) {
            await expectFieldError(page, label);
        }
        await expect(page).toHaveURL(/\/users\/create$/);
    });

    test('un correo ya usado no pasa', async ({ page }) => {
        const form = new UserFormPage(page);

        await form.gotoCreate();
        await form.fill({ name: uniqueName(), email: SEEDED_USERS.member.email, password: STRONG_PASSWORD });
        await form.save();

        await expectFieldError(page, 'Correo electrónico');
        await expect(form.name).not.toHaveValue('');
    });

    test('los permisos directos se suman a los del rol y surten efecto', async ({ page, asGuest }) => {
        const form = new UserFormPage(page);
        const email = uniqueEmail('permisos');

        await form.gotoCreate();
        await form.fill({ name: uniqueName(), email, password: STRONG_PASSWORD, role: 'Administrador' });
        await expect(form.permission('Eliminar usuarios')).toBeChecked();
        await expect(form.permission('Eliminar usuarios')).toBeDisabled();

        await form.fill({ role: 'Usuario' });
        await expect(form.permission('Eliminar usuarios')).not.toBeChecked();
        await form.permission('Ver usuarios').check();
        await form.save();
        await expect(page).toHaveURL(/\/users$/);

        const login = new LoginPage(asGuest);
        await login.goto();
        await login.login(email, STRONG_PASSWORD);
        await login.menuItem('Usuarios').click();
        await expect(new UsersPage(asGuest).heading).toBeVisible();
        await expect(new UsersPage(asGuest).create).toHaveCount(0);
    });
});

test.describe('Usuarios · crear como editor', () => {
    test.use({ role: 'editor' });

    test('no se puede conceder un rol ni un permiso que no se tiene', async ({ page }) => {
        const form = new UserFormPage(page);

        await form.gotoCreate();
        await expect(form.permission('Eliminar usuarios')).toBeDisabled();
        await expect(form.permission('Editar usuarios')).toBeEnabled();

        const email = uniqueEmail('escalada');
        await form.fill({ name: uniqueName(), email, password: STRONG_PASSWORD, role: 'Administrador' });
        await form.save();
        await expectFieldError(page, 'Rol');
    });
});
