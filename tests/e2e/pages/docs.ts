import { App } from './app';

export class DocsPage extends App {
    readonly heading = this.title(/./);
    readonly document = this.page.getByRole('article');
    readonly contents = this.page.getByRole('navigation', { name: 'En esta página' });
    readonly backToIndex = this.page.getByRole('link', { name: 'Volver al índice' });
    readonly source = this.page.getByRole('link', { name: 'Ver en GitHub' });

    async goto(path = '') {
        await this.page.goto(`/docs${path}`);
    }
}
