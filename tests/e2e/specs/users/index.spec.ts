import { expect, test } from '../../fixtures';
import { UsersPage } from '../../pages/users';
import { uniqueName } from '../../support/data';
import { SEEDED_USERS } from '../../support/users';

test.describe('Usuarios · listado', () => {
    test('muestra las cuentas y oculta a los superadmin', async ({ page, harness }) => {
        const { email } = await harness.createUser({ role: 'Administrador' });
        const users = new UsersPage(page);

        await harness.loginAs(email);
        await users.goto();

        for (const role of ['editor', 'viewer', 'member'] as const) {
            await users.find(SEEDED_USERS[role].email);
            await expect(users.rows).toHaveCount(1);
            await expect(users.row(SEEDED_USERS[role].email)).toBeVisible();
        }

        await users.find(SEEDED_USERS.superadmin.email);
        await expect(page.getByText('Ningún usuario coincide con estos filtros.')).toBeVisible();
    });

    test.describe('como superadmin', () => {
        test.use({ role: 'superadmin' });

        test('el buscador y el rol filtran la tabla', async ({ page, harness }) => {
            const group = uniqueName('Filtro');
            const admin = await harness.createUser({ name: `${group} A`, role: 'Administrador' });
            const user = await harness.createUser({ name: `${group} B` });
            const users = new UsersPage(page);

            await users.goto();
            await users.find(group);
            await expect(users.rows).toHaveCount(2);

            await users.filterBy('Rol', 'Administrador');
            await expect(users.rows).toHaveCount(1);
            await expect(users.row(admin.email)).toBeVisible();

            await users.find(user.email);
            await expect(page.getByText('Ningún usuario coincide con estos filtros.')).toBeVisible();
        });

        test('se ordena por columna sin perder el filtro', async ({ page, harness }) => {
            const group = uniqueName('Orden');
            await harness.createUser({ name: `${group} B` });
            await harness.createUser({ name: `${group} A` });
            const users = new UsersPage(page);
            const column = users.header('Usuario');

            await users.goto();
            await users.find(group);
            await users.sortBy('Usuario');
            await expect(column).toHaveAttribute('aria-sort', 'ascending');
            await expect(users.rows.first()).toContainText(`${group} A`);

            await users.sortBy('Usuario');
            await expect(column).toHaveAttribute('aria-sort', 'descending');
            await expect(users.rows.first()).toContainText(`${group} B`);
            await expect(users.rows).toHaveCount(2);
        });

        test('«Nuevo usuario» lleva al formulario', async ({ page }) => {
            const users = new UsersPage(page);

            await users.goto();
            await users.create.click();

            await expect(users.title('Nuevo usuario')).toBeVisible();
        });
    });
});
