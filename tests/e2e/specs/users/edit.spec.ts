import { expect, test } from '../../fixtures';
import { LoginPage } from '../../pages/auth';
import { UserFormPage, UsersPage } from '../../pages/users';
import { uniqueName } from '../../support/data';
import { DEFAULT_PASSWORD } from '../../support/users';

test.describe('Usuarios · editar', () => {
    test.use({ role: 'superadmin' });

    test('se cambia el nombre desde la fila y la contraseña sigue sirviendo', async ({ page, harness, asGuest }) => {
        const name = uniqueName('Original');
        const { email } = await harness.createUser({ name });
        const users = new UsersPage(page);
        const form = new UserFormPage(page);
        const renamed = uniqueName('Renombrada');

        await users.goto();
        await users.find(email);
        await users.edit(email);

        await expect(form.title('Editar usuario')).toBeVisible();
        await expect(form.name).toHaveValue(name);
        await expect(form.email).toHaveValue(email);
        await expect(form.password).toHaveAttribute('placeholder', 'Dejar en blanco para no cambiar');
        await expect(form.password).toHaveAccessibleDescription(/Cambiarla cierra sus sesiones/);

        await form.fill({ name: renamed });
        await form.save();
        await expect(users.toast('Usuario actualizado.')).toBeVisible();
        await users.find(email);
        await expect(users.row(email)).toContainText(renamed);

        const login = new LoginPage(asGuest);
        await login.goto();
        await login.login(email, DEFAULT_PASSWORD);
        await expect(asGuest.getByText(`Hola, ${renamed}`)).toBeVisible();
    });

    test('sin users.edit no se abre el formulario de otro', async ({ harness, asViewer }) => {
        const { id } = await harness.createUser();

        const response = await asViewer.request.get(`/users/${id}/edit`, { maxRedirects: 0 });

        expect(response.status()).toBe(403);
    });
});
