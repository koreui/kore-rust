import { expect, test } from '../../fixtures';
import { App } from '../../pages/app';
import { InvitationsPage } from '../../pages/auth';
import { UsersPage } from '../../pages/users';
import { WebhooksPage } from '../../pages/webhooks';
import { uniqueName } from '../../support/data';

test.describe('Tablas', () => {
    test.use({ role: 'superadmin' });

    test('cambiar de página o de tamaño conserva el filtro y el orden', async ({ page, harness }) => {
        const group = uniqueName('Tabla');
        const users = new UsersPage(page);
        const names = Array.from({ length: 26 }, (_, index) => `${group} ${String(index + 1).padStart(2, '0')}`);
        await Promise.all(names.map((name) => harness.createUser({ name })));

        await users.goto();
        await users.find(group);
        await expect(users.results(1, 25, 26)).toBeVisible();
        await expect(users.pageSize).toHaveValue('25');
        await users.sortBy('Usuario');
        await expect(users.rows.first()).toContainText(`${group} 01`);
        await users.sortBy('Usuario');
        await expect(users.rows.first()).toContainText(`${group} 26`);

        await users.goToPage(2);
        await expect(users.results(26, 26, 26)).toBeVisible();
        await expect(users.rows).toHaveCount(1);
        await expect(users.row(`${group} 01`)).toBeVisible();

        // Con otro tamaño, la página 2 ya no es la misma: se vuelve a la primera...
        await users.pageSize.selectOption('10');
        await expect(users.results(1, 10, 26)).toBeVisible();
        await expect(users.rows).toHaveCount(10);
        await expect(users.rows.first()).toContainText(`${group} 26`);

        await users.goToPage(3);
        await expect(users.results(21, 26, 26)).toBeVisible();
        await expect(users.rows.last()).toContainText(`${group} 01`);
    });

    test('las columnas ocultas se recuerdan, y sólo en su tabla', async ({ page }) => {
        const invitations = new InvitationsPage(page);
        const webhooks = new WebhooksPage(page);
        const users = new UsersPage(page);
        await invitations.create({ note: uniqueName('Columnas') });
        await webhooks.store(uniqueName('Columnas'));

        const tables: { table: App & { goto(): Promise<void> }; kept: string }[] = [
            { table: users, kept: 'Rol' },
            { table: invitations, kept: 'Rol' },
            { table: webhooks, kept: 'Estado' },
        ];

        for (const { table, kept } of tables) {
            await table.goto();
            await expect(table.header('Creado')).toBeVisible();

            await table.toggleColumn('Creado');
            await expect(table.header('Creado')).toHaveCount(0);

            await page.reload();
            await expect(table.header(kept)).toBeVisible();
            await expect(table.header('Creado')).toHaveCount(0);
        }

        await users.goto();
        await users.toggleColumn('Creado');
        await expect(users.header('Creado')).toBeVisible();
    });
});
