import { Head, Link } from '@inertiajs/react';
import { useT } from '@/lib/t';

/** El texto del framework cuando la denegación no trae motivo. */
const plainDenial = 'This action is unauthorized.';

export default function ErrorPage({ error }: { error: { status: number; message: string } }) {
    const t = useT();
    const messages: Record<number, string> = {
        403: t('No tienes permiso para ver esta página.'),
        404: t('Esta página no existe.'),
        419: t('La página caducó. Recárgala y vuelve a intentarlo.'),
        429: t('Demasiadas peticiones. Espera un momento y vuelve a intentarlo.'),
        503: t('Estamos en mantenimiento. Vuelve en unos minutos.'),
    };
    const reason = error.status === 403 && error.message !== plainDenial ? error.message : undefined;
    const message = reason ?? messages[error.status] ?? t('Algo falló de nuestro lado. Ya quedó registrado.');

    return (
        <>
            <Head title={message} />

            <main className="mx-auto grid min-h-screen max-w-md content-center gap-3 px-4">
                <h1 className="text-xl font-semibold text-balance">{message}</h1>
                <p className="text-sm text-muted">{t('Error :status', { status: error.status })}</p>
                <Link href="/" className="text-accent underline">
                    {t('Volver al inicio')}
                </Link>
            </main>
        </>
    );
}
