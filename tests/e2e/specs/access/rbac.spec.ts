import { expect, test } from '../../fixtures';
import { PROFILES, roleOf, SCREENS } from '../../fixtures/access-map';

// Con `request` y sin seguir redirecciones se ve lo que responde el servidor, no dónde se acaba...
for (const profile of PROFILES) {
    test.describe(`Acceso · ${profile}`, () => {
        test.use({ role: roleOf(profile) });

        for (const { path, access } of SCREENS) {
            const expected = access[profile];

            test(`${path} → ${expected}`, async ({ page, baseURL }) => {
                const response = await page.request.get(path, { maxRedirects: 0 });

                if (typeof expected === 'number') {
                    expect(response.status()).toBe(expected);
                } else {
                    expect([302, 303]).toContain(response.status());
                    expect(new URL(response.headers()['location'] ?? '', baseURL).pathname).toBe(expected);
                }
            });
        }
    });
}
