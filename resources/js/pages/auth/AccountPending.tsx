import { Link } from '@inertiajs/react';
import { Alert } from '@/components/alert';
import { AuthLayout } from '@/layouts/auth-layout';
import { useT } from '@/lib/t';

export default function AccountPending() {
    const t = useT();

    return (
        <AuthLayout
            title={t('Tu cuenta está en revisión')}
            description={t('Te avisaremos en cuanto quede activada.')}
            footer={
                <Link href="/logout" method="post" as="button" className="cursor-pointer underline">
                    {t('Cerrar sesión')}
                </Link>
            }
        >
            <Alert title={t('Estamos revisando tu alta')}>
                {t(
                    'Un administrador tiene que activar tu cuenta antes de que puedas usar la aplicación. No hace falta que hagas nada más.',
                )}
            </Alert>
        </AuthLayout>
    );
}
