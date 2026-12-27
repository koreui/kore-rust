import { Form } from '@inertiajs/react';
import { Button } from '@/components/button';
import { PasswordField } from '@/components/field';
import { AuthLayout } from '@/layouts/auth-layout';
import { useT } from '@/lib/t';

export default function ConfirmPassword() {
    const t = useT();

    return (
        <AuthLayout title={t('Confirmar contraseña')} description={t('Confirma tu contraseña para continuar.')}>
            <Form action="/user/confirm-password" method="post" resetOnError className="grid gap-4">
                {({ errors, processing }) => (
                    <>
                        <PasswordField
                            label={t('Contraseña')}
                            name="password"
                            autoComplete="current-password"
                            autoFocus
                            required
                            error={errors.password}
                        />
                        <Button type="submit" disabled={processing}>
                            {t('Confirmar')}
                        </Button>
                    </>
                )}
            </Form>
        </AuthLayout>
    );
}
