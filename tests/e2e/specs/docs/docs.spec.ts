import { expect, test } from '../../fixtures';
import { DocsPage } from '../../pages/docs';

test.describe('Documentación', () => {
    test('el índice es el README de docs/ y lleva a un documento', async ({ page }) => {
        const docs = new DocsPage(page);

        await docs.goto();
        await expect(page).toHaveTitle(/^Documentación de Kore Rust · /);
        await docs.document.getByRole('link', { name: 'Decisiones' }).click();

        await expect(page).toHaveURL(/\/docs\/decisiones$/);
        await expect(docs.heading).toHaveText('Decisiones');
    });

    test('la lista del índice llega a los módulos, con sus tablas', async ({ page }) => {
        const docs = new DocsPage(page);

        await docs.goto();
        await page.getByRole('link', { name: 'Webhooks', exact: true }).click();

        await expect(docs.heading).toHaveText('Webhooks');
        await expect(docs.document.getByRole('table').first()).toBeVisible();

        await docs.backToIndex.click();
        await expect(docs.heading).toHaveText('Documentación de Kore Rust');
    });

    test('el índice lateral salta a la sección', async ({ page }) => {
        const docs = new DocsPage(page);

        await docs.goto('/modules/webhooks');
        const link = docs.contents.getByRole('link').last();
        const section = (await link.textContent()) ?? '';
        await link.click();

        await expect(page).toHaveURL(/#.+/);
        await expect(docs.document.getByRole('heading', { name: section, exact: true })).toBeInViewport();
    });

    test('los enlaces entre documentos se quedan en el visor', async ({ page }) => {
        const docs = new DocsPage(page);

        await docs.goto('/modules/users');
        await docs.document.locator('a[href="/docs/modules/auth"]').first().click();

        await expect(page).toHaveURL(/\/docs\/modules\/auth$/);
    });

    test('cada documento enlaza a su original', async ({ page }) => {
        const docs = new DocsPage(page);

        await docs.goto('/modules/webhooks');

        await expect(docs.source).toHaveAttribute(
            'href',
            'https://github.com/acme/kore-rust/blob/main/docs/modules/webhooks.md',
        );
    });

    // Peticiones crudas: el navegador normaliza los `..` antes de enviarlos...
    test('no se sale de docs/ ni se sirve lo que no existe', async ({ request }) => {
        for (const path of ['..%2F.env', 'modules%2F..%2F..%2F.env', 'no-existe', 'AGENTS', '..%2FAGENTS']) {
            expect((await request.get(`/docs/${path}`)).status(), path).toBe(404);
        }
    });
});
