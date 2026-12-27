import { expect } from '@playwright/test';
import { App } from './app';

export class WebhooksPage extends App {
    readonly heading = this.title('Webhooks');
    readonly create = this.page.getByRole('main').getByRole('link', { name: 'Crear endpoint' });
    readonly secret = this.page.locator('code');

    async goto() {
        await this.page.goto('/webhooks');
    }

    async find(name: string) {
        await this.search('Buscar por nombre o URL', name);
    }

    /** Lo da de alta y deja abierto su detalle, con el secreto a la vista. */
    async store(name: string) {
        await this.page.goto('/webhooks/create');
        await this.page.getByLabel('Nombre').fill(name);
        // Una IP pública no necesita DNS, y ninguna prueba publica eventos que la llamen...
        await this.page.getByLabel('URL de destino').fill(`https://1.1.1.1/hooks/${encodeURIComponent(name)}`);
        await this.page.getByLabel('auth.api_token.issued').check();
        await this.page.getByRole('button', { name: 'Guardar' }).click();
        await expect(this.page).toHaveURL(/\/webhooks\/[0-9a-f-]{36}$/);
    }
}
