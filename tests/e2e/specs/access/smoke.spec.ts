import { expect, test } from '../../fixtures';
import { PROFILES, roleOf, SCREENS } from '../../fixtures/access-map';

for (const profile of PROFILES) {
    test.describe(`Pantallas · ${profile}`, () => {
        test.use({ role: roleOf(profile) });

        for (const { path, heading } of SCREENS.filter(({ access }) => access[profile] === 200)) {
            test(`${path} carga entera`, async ({ page }) => {
                const response = await page.goto(path);

                expect(response?.status()).toBe(200);
                await expect(page).toHaveURL(new RegExp(`${path}$`));
                await expect(page.getByRole('heading', { level: 1, name: heading })).toBeVisible();

                // Un texto traducido al que no le llegó su dato enseña el hueco: «Hola, :name»...
                const text = await page.evaluate(() => {
                    const body = document.body.cloneNode(true) as HTMLElement;
                    body.querySelectorAll('pre, code, script, style, article').forEach((node) => node.remove());

                    return body.textContent ?? '';
                });
                expect(text.match(/(?<![\w:]):[a-z_]{2,}/g) ?? []).toEqual([]);
            });
        }
    });
}
