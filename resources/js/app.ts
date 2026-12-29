import '../css/app.css';
import { createInertiaApp, Link, router, usePage } from '@inertiajs/vue3';
import { createKoreUi } from '@kore-ui/vue';

void createInertiaApp({
    serverHead: true,
    progress: { color: 'var(--kore-primary)' },
    // Una vez por aplicación creada: con SSR, una por petición.
    withApp(app, { page }) {
        const current = usePage();

        app.use(
            createKoreUi({
                locale: page.props.locale.startsWith('en') ? 'en' : 'es',
                link: Link,
                currentUrl: typeof window === 'undefined' ? () => page.url : () => current.url,
                cookies: page.props.kore_cookies,
            }),
        );
    },
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
