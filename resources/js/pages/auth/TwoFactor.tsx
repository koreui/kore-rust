import { Form, router } from '@inertiajs/react';
import { useState } from 'react';
import { Button } from '@/components/button';
import { Card } from '@/components/card';
import { ConfirmDialog } from '@/components/confirm-dialog';
import { CopyButton } from '@/components/copy-button';
import { TextField } from '@/components/field';
import { AppLayout } from '@/layouts/app-layout';
import { useT } from '@/lib/t';

const url = '/user/two-factor-authentication';

interface Props {
    /** La activación a medias: falta confirmar el primer código. */
    setup: { qr_code: string; secret: string } | null;
    /** `null` si no está activada; vacía si ya se usaron todos. */
    recovery_codes: string[] | null;
}

export default function TwoFactor({ setup, recovery_codes }: Props) {
    const t = useT();

    return (
        <AppLayout title={t('Verificación en dos pasos')}>
            <div className="max-w-xl">
                {recovery_codes ? <Enabled codes={recovery_codes} /> : setup ? <Setup {...setup} /> : <Disabled />}
            </div>
        </AppLayout>
    );
}

function Disabled() {
    const t = useT();

    return (
        <Card
            title={t('Desactivada')}
            description={t('Al entrar te pediremos también un código de tu aplicación de autenticación.')}
        >
            <div>
                <Button onClick={() => router.post(url)}>{t('Activar')}</Button>
            </div>
        </Card>
    );
}

function Setup({ qr_code, secret }: { qr_code: string; secret: string }) {
    const t = useT();

    return (
        <Card
            title={t('Escanea el código')}
            description={t('Hazlo con tu aplicación de autenticación y escribe el código que te muestre.')}
        >
            <img
                src={`data:image/svg+xml,${encodeURIComponent(qr_code)}`}
                alt={t('Código QR para la aplicación de autenticación')}
                className="size-48 rounded-md"
            />
            <div className="grid justify-items-start gap-2 text-sm">
                <p className="text-muted">{t('Si no puedes escanearlo, escribe esta clave:')}</p>
                <code className="font-mono break-all">{secret}</code>
                <CopyButton value={secret} />
            </div>
            <Form action="/user/confirmed-two-factor-authentication" method="post" resetOnError className="grid gap-4">
                {({ errors, processing }) => (
                    <>
                        <TextField
                            label={t('Código')}
                            name="code"
                            inputMode="numeric"
                            autoComplete="one-time-code"
                            required
                            error={errors.code}
                        />
                        <div className="flex flex-wrap gap-3">
                            <Button type="submit" disabled={processing}>
                                {t('Confirmar')}
                            </Button>
                            <Button variant="secondary" onClick={() => router.delete(url)}>
                                {t('Cancelar')}
                            </Button>
                        </div>
                    </>
                )}
            </Form>
        </Card>
    );
}

function Enabled({ codes }: { codes: string[] }) {
    const t = useT();
    const [disabling, setDisabling] = useState(false);

    return (
        <Card
            title={t('Activada')}
            description={t('Guarda estos códigos de recuperación: cada uno sirve una vez si pierdes el teléfono.')}
        >
            {codes.length > 0 ? (
                <ul className="grid gap-1 font-mono text-sm sm:grid-cols-2">
                    {codes.map((code) => (
                        <li key={code}>{code}</li>
                    ))}
                </ul>
            ) : (
                <p className="text-sm">{t('Ya usaste todos los códigos. Genera otros.')}</p>
            )}
            <div className="flex flex-wrap gap-3">
                {codes.length > 0 && <CopyButton value={codes.join('\n')} />}
                <Button variant="secondary" onClick={() => router.post('/user/two-factor-recovery-codes')}>
                    {t('Generar otros códigos')}
                </Button>
                <Button variant="danger" onClick={() => setDisabling(true)}>
                    {t('Desactivar')}
                </Button>
            </div>
            <ConfirmDialog
                open={disabling}
                title={t('¿Desactivar la verificación en dos pasos?')}
                description={t('Tu contraseña bastará para entrar en tu cuenta.')}
                confirmLabel={t('Desactivar')}
                onConfirm={() => router.delete(url)}
                onClose={() => setDisabling(false)}
            />
        </Card>
    );
}
