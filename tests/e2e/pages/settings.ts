import { App } from './app';

export class SettingsPage extends App {
    readonly heading = this.title('Ajustes');
    readonly organization = this.page.getByLabel('Nombre de la organización', { exact: true });
    readonly restoreOrganization = this.page.getByRole('button', { name: 'Restablecer: Nombre de la organización' });

    async goto() {
        await this.page.goto('/settings');
    }

    async save() {
        await this.page.getByRole('button', { name: 'Guardar', exact: true }).click();
    }

    /** El nombre de la organización encabeza la barra lateral de todas las pantallas. */
    brand(name: string) {
        return this.page.getByRole('complementary').getByRole('link', { name });
    }
}
