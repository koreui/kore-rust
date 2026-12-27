import { fileURLToPath } from 'node:url';
import { expect, test } from '../../fixtures';
import { UserFormPage, UsersPage } from '../../pages/users';

const PHOTO = fileURLToPath(new URL('../../fixtures/files/avatar.png', import.meta.url));

test.describe('Usuarios · foto', () => {
    test.use({ role: 'superadmin' });

    test('la foto subida es la vigente, sale en el listado y se puede quitar', async ({ page, harness }) => {
        const { id, email } = await harness.createUser();
        const form = new UserFormPage(page);
        const users = new UsersPage(page);
        const image = users.row(email).locator('img');

        await form.gotoEdit(id);
        await form.uploadPhoto(PHOTO);
        await expect(form.toast('Archivo guardado.')).toBeVisible();
        await expect(form.replacePhoto).toBeVisible();
        await expect(page.getByText('avatar.png')).toBeVisible();

        await users.goto();
        await users.find(email);
        await expect(image).toBeVisible();
        // Que el navegador la haya descargado y entendido, no sólo que haya una etiqueta...
        await expect.poll(() => image.evaluate((element: HTMLImageElement) => element.naturalWidth)).toBeGreaterThan(0);

        await form.gotoEdit(id);
        await page.getByRole('button', { name: 'Quitar', exact: true }).click();
        await form.dialog('¿Quitar este archivo?').getByRole('button', { name: 'Quitar' }).click();
        await expect(form.toast('Archivo retirado.')).toBeVisible();
        await expect(form.photo).toBeVisible();
    });

    test('un archivo que no es una imagen se rechaza', async ({ page, harness }) => {
        const { id } = await harness.createUser();
        const form = new UserFormPage(page);

        await form.gotoEdit(id);
        await form.photo.setInputFiles({
            name: 'foto.png',
            mimeType: 'image/png',
            buffer: Buffer.from('no soy un png'),
        });
        await page.getByRole('button', { name: 'Guardar archivo' }).click();

        await expect(form.photo).toHaveAttribute('aria-invalid', 'true');
        await expect(form.replacePhoto).toHaveCount(0);
    });
});
