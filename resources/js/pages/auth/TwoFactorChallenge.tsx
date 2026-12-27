import { Form } from '@inertiajs/react';
import { Button } from '@/components/button';
import { TextField } from '@/components/field';
import { AuthLayout } from '@/layouts/auth-layout';
import { useT } from '@/lib/t';

export default function TwoFactorChallenge() {
    const t = useT();

    return (
        <AuthLayout
            title={t('Verificación en dos pasos')}
            description={t('Escribe el código de tu aplicación de autenticación o un código de recuperación.')}
        >
            <Form action="/two-factor-challenge" method="post" resetOnError className="grid gap-4">
                {({ errors, processing }) => (
                    <>
                        <TextField
                            label={t('Código')}
                            name="code"
                            autoComplete="one-time-code"
                            autoFocus
                            required
                            error={errors.code}
                        />
                        <Button type="submit" disabled={processing}>
                            {t('Continuar')}
                        </Button>
                    </>
                )}
            </Form>
        </AuthLayout>
    );
}
