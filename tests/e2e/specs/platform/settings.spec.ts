import { expect, test } from '../../fixtures';
import { SettingsPage } from '../../pages/settings';
import { uniqueName } from '../../support/data';

// Los ajustes son de toda la instalación: ningún otro spec puede depender del nombre de la organización...
test.describe('Ajustes', () => {
    test.use({ role: 'superadmin' });

    test('el nombre de la organización encabeza todas las pantallas y se puede restablecer', async ({ page }) => {
        const settings = new SettingsPage(page);
        const name = uniqueName('Organización');

        await settings.goto();
        await settings.organization.fill(name);
        await settings.save();
        await expect(settings.toast('Ajustes guardados correctamente.')).toBeVisible();
        await expect(settings.brand(name)).toBeVisible();

        await page.goto('/dashboard');
        await expect(settings.brand(name)).toBeVisible();

        await settings.goto();
        await settings.restoreOrganization.click();
        await expect(settings.toast('El ajuste volvió a su valor por defecto.')).toBeVisible();
        await expect(settings.organization).toHaveValue('Kore');
        await expect(settings.brand('Kore')).toBeVisible();
    });

    test('el servidor rechaza un nombre demasiado largo', async ({ page }) => {
        const settings = new SettingsPage(page);

        await settings.goto();
        await settings.organization.fill('F'.repeat(300));
        await settings.save();

        await expect(settings.organization).toHaveAttribute('aria-invalid', 'true');
        await expect(settings.organization).toHaveAccessibleDescription(/255/);
    });
});
