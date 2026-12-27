import { Form, Link } from '@inertiajs/react';
import { Button } from '@/components/button';
import { AuthLayout } from '@/layouts/auth-layout';
import { useT } from '@/lib/t';

export default function VerifyEmail({ email }: { email: string }) {
    const t = useT();

    return (
        <AuthLayout
            title={t('Verifica tu correo')}
            description={t('Enviamos un enlace a :email. Ábrelo para continuar.', { email })}
            footer={
                <Link href="/logout" method="post" as="button" className="cursor-pointer underline">
                    {t('Cerrar sesión')}
                </Link>
            }
        >
            <Form action="/email/verification-notification" method="post">
                {({ processing }) => (
                    <Button type="submit" disabled={processing}>
                        {t('Reenviar el enlace')}
                    </Button>
                )}
            </Form>
        </AuthLayout>
    );
}
