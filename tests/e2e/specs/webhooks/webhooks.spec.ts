import { expect, test } from '../../fixtures';
import { WebhooksPage } from '../../pages/webhooks';
import { uniqueName } from '../../support/data';

test.describe('Webhooks', () => {
    test.use({ role: 'superadmin' });

    test('el alta ofrece el catálogo de eventos', async ({ page }) => {
        const webhooks = new WebhooksPage(page);

        await webhooks.goto();
        await webhooks.create.click();

        await expect(webhooks.title('Nuevo endpoint')).toBeVisible();
        await expect(page.getByLabel(/^Todos los eventos/)).toBeVisible();
        await expect(page.getByLabel('auth.api_token.issued')).toBeVisible();
    });

    test('el secreto se enseña una vez y el endpoint queda en la tabla', async ({ page }) => {
        const webhooks = new WebhooksPage(page);
        const name = uniqueName('Hook');

        await webhooks.store(name);
        await expect(page.getByText('Cópialo ahora', { exact: true })).toBeVisible();
        expect((await webhooks.secret.inputValue()).length).toBeGreaterThan(30);

        await page.reload();
        await expect(webhooks.detail(name)).toBeVisible();
        await expect(webhooks.secret).toHaveCount(0);

        await webhooks.goto();
        await webhooks.find(name);
        await expect(webhooks.row(name)).toContainText('Activo');
    });

    test('rotar el secreto enseña uno distinto', async ({ page }) => {
        const webhooks = new WebhooksPage(page);
        await webhooks.store(uniqueName('Rotar'));
        const before = await webhooks.secret.inputValue();

        await page.getByRole('button', { name: 'Rotar secreto' }).click();
        await webhooks.rotation.getByRole('button', { name: 'Rotar secreto' }).click();

        await expect(webhooks.toast('Cópialo ahora: no se vuelve a mostrar.')).toBeVisible();
        await expect(webhooks.secret).not.toHaveValue(before);
    });

    test('se apaga desde la edición y se elimina', async ({ page }) => {
        const webhooks = new WebhooksPage(page);
        const name = uniqueName('Editar');
        await webhooks.store(name);

        await page.getByRole('link', { name: 'Editar' }).click();
        // El detalle también dice «Activo»: hay que esperar al formulario. La casilla nativa no se ve, se pulsa su etiqueta...
        await expect(page.getByRole('switch', { name: 'Activo' })).toBeChecked();
        await page.getByText('Activo', { exact: true }).click();
        await expect(page.getByRole('switch', { name: 'Activo' })).not.toBeChecked();
        await page.getByRole('button', { name: 'Guardar' }).click();
        await expect(webhooks.toast('Endpoint guardado correctamente.')).toBeVisible();
        await expect(page.getByRole('main').getByText('Inactivo', { exact: true })).toBeVisible();

        await webhooks.goto();
        await webhooks.find(name);
        await webhooks.rowAction(name, 'Eliminar');
        await expect(webhooks.deletion).toContainText(name);
        await webhooks.deletion.getByRole('button', { name: 'Eliminar' }).click();
        await expect(webhooks.toast('Endpoint eliminado.')).toBeVisible();
        await expect(webhooks.row(name)).toHaveCount(0);
    });

    test('un destino de la red interna se rechaza', async ({ page }) => {
        await page.goto('/webhooks/create');
        await page.getByLabel('Nombre').fill(uniqueName('Interno'));
        await page.getByLabel('URL de destino').fill('https://127.0.0.1/hooks');
        await page.getByLabel('auth.api_token.issued').check();
        await page.getByRole('button', { name: 'Guardar' }).click();

        await expect(page.getByLabel('URL de destino')).toHaveAttribute('aria-invalid', 'true');
    });

    test('sin webhooks.manage el detalle es un 403', async ({ page, asViewer }) => {
        const webhooks = new WebhooksPage(page);
        await webhooks.store(uniqueName('Ajeno'));

        const response = await asViewer.request.get(new URL(page.url()).pathname, { maxRedirects: 0 });

        expect(response.status()).toBe(403);
    });
});
