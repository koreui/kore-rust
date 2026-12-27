import { Form } from '@inertiajs/react';
import { Button } from '@/components/button';
import { Card } from '@/components/card';
import { PasswordField, TextField } from '@/components/field';
import { AppLayout } from '@/layouts/app-layout';
import { useT } from '@/lib/t';

export default function Profile({ name, email }: { name: string; email: string }) {
    const t = useT();

    return (
        <AppLayout title={t('Mi perfil')}>
            <div className="grid max-w-xl gap-6">
                <Card
                    title={t('Datos de la cuenta')}
                    description={t('Si cambias el correo, tendrás que verificarlo otra vez.')}
                >
                    <Form
                        action="/user/profile-information"
                        method="put"
                        options={{ preserveScroll: true }}
                        className="grid gap-4"
                    >
                        {({ errors, processing }) => (
                            <>
                                <TextField
                                    label={t('Nombre completo')}
                                    name="name"
                                    autoComplete="name"
                                    defaultValue={name}
                                    required
                                    error={errors.name}
                                />
                                <TextField
                                    label={t('Correo electrónico')}
                                    name="email"
                                    type="email"
                                    autoComplete="email"
                                    defaultValue={email}
                                    required
                                    error={errors.email}
                                />
                                <div>
                                    <Button type="submit" disabled={processing}>
                                        {t('Guardar')}
                                    </Button>
                                </div>
                            </>
                        )}
                    </Form>
                </Card>

                <Card
                    title={t('Contraseña')}
                    description={t('Cambiarla cierra tus otras sesiones y retira tus tokens de la API.')}
                >
                    <Form
                        action="/user/password"
                        method="put"
                        options={{ preserveScroll: true }}
                        resetOnSuccess
                        resetOnError
                        className="grid gap-4"
                    >
                        {({ errors, processing }) => (
                            <>
                                <PasswordField
                                    label={t('Contraseña actual')}
                                    name="current_password"
                                    autoComplete="current-password"
                                    required
                                    error={errors.current_password}
                                />
                                <PasswordField
                                    label={t('Nueva contraseña')}
                                    name="password"
                                    autoComplete="new-password"
                                    required
                                    hint={t('Al menos 10 caracteres, con letras y números.')}
                                    error={errors.password}
                                />
                                <PasswordField
                                    label={t('Confirmar contraseña')}
                                    name="password_confirmation"
                                    autoComplete="new-password"
                                    required
                                />
                                <div>
                                    <Button type="submit" disabled={processing}>
                                        {t('Cambiar contraseña')}
                                    </Button>
                                </div>
                            </>
                        )}
                    </Form>
                </Card>
            </div>
        </AppLayout>
    );
}
