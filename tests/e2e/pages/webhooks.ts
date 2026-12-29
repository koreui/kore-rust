import { expect } from '@playwright/test';
import { App } from './app';

export class WebhooksPage extends App {
    readonly heading = this.title('Webhooks');
    readonly create = this.page.getByRole('main').getByRole('link', { name: 'Nuevo endpoint' });
    readonly secret = this.page.getByLabel('Secreto', { exact: true });

    async goto() {
        await this.page.goto('/webhooks');
    }

    async find(name: string) {
        await this.search(name);
    }

    /** El nombre del endpoint, en su detalle. */
    detail(name: string) {
        return this.page.getByRole('heading', { level: 2, name });
    }

    readonly deletion = this.confirmation('¿Eliminar este endpoint y todas sus entregas?');
    readonly rotation = this.confirmation('¿Rotar el secreto?');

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
