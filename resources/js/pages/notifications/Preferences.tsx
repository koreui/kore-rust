import { Link, useForm } from '@inertiajs/react';
import { Alert } from '@/components/alert';
import { Button, buttonClass } from '@/components/button';
import { Card } from '@/components/card';
import { CheckboxField } from '@/components/field';
import { AppLayout } from '@/layouts/app-layout';
import { useT } from '@/lib/t';
import type { NotificationCategory } from '@/types/generated/NotificationCategory';

interface Preference {
    category: NotificationCategory;
    label: string;
    in_app: boolean;
    mail: boolean;
    push: boolean;
}

interface Props {
    preferences: Preference[];
    push_available: boolean;
}

export default function Preferences({ preferences, push_available }: Props) {
    const t = useT();
    const form = useForm({ preferences });

    const channels = [
        { channel: 'in_app', label: t('En la bandeja') },
        { channel: 'mail', label: t('Correo') },
        ...(push_available ? [{ channel: 'push', label: t('Push') } as const] : []),
    ] as const;

    function change(category: NotificationCategory, values: Partial<Preference>) {
        form.setData(
            'preferences',
            form.data.preferences.map((preference) =>
                preference.category === category ? { ...preference, ...values } : preference,
            ),
        );
    }

    return (
        <AppLayout
            title={t('Preferencias de notificación')}
            actions={
                <Link href="/notifications" className={buttonClass('secondary')}>
                    {t('Volver a la bandeja')}
                </Link>
            }
        >
            <form
                onSubmit={(event) => {
                    event.preventDefault();
                    form.put('/notifications/preferences', { preserveScroll: true });
                }}
            >
                <Card title={t('Canales')} description={t('Elige de qué te avisamos y por dónde.')}>
                    {form.data.preferences.map((preference) => (
                        <fieldset key={preference.category} className="rounded-md border border-line px-4 pb-2">
                            <legend className="px-1 text-sm font-medium">{preference.label}</legend>
                            <div className="grid gap-x-4 sm:grid-cols-3">
                                {channels.map(({ channel, label }) => (
                                    <CheckboxField
                                        key={channel}
                                        label={label}
                                        checked={preference[channel]}
                                        onChange={({ target }) =>
                                            change(preference.category, { [channel]: target.checked })
                                        }
                                    />
                                ))}
                            </div>
                        </fieldset>
                    ))}

                    {!push_available && (
                        <Alert title={t('Canales disponibles')}>
                            {t(
                                'Los avisos llegan a tu bandeja y, si lo pides, por correo. Las notificaciones push necesitan el módulo de dispositivos.',
                            )}
                        </Alert>
                    )}

                    <div className="flex justify-end">
                        <Button type="submit" disabled={form.processing}>
                            {t('Guardar preferencias')}
                        </Button>
                    </div>
                </Card>
            </form>
        </AppLayout>
    );
}
