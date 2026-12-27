import { Link, useForm } from '@inertiajs/react';
import type { SubmitEvent } from 'react';
import { Alert } from '@/components/alert';
import { Button, buttonClass } from '@/components/button';
import { CheckboxField, TextField } from '@/components/field';
import { AppLayout } from '@/layouts/app-layout';
import { useT } from '@/lib/t';
import type { Choice } from '@/types';

interface Props {
    endpoint: { uuid: string; name: string; url: string; subscribed_events: string[]; active: boolean } | null;
    events: Choice<string>[];
}

export default function WebhookForm({ endpoint, events }: Props) {
    const t = useT();
    const { data, setData, post, put, processing, errors } = useForm({
        name: endpoint?.name ?? '',
        url: endpoint?.url ?? '',
        events: endpoint?.subscribed_events ?? ([] as string[]),
        active: endpoint?.active ?? true,
    });
    const eventsError = Object.entries(errors).find(([field]) => field.startsWith('events'))?.[1];

    function submit(event: SubmitEvent) {
        event.preventDefault();

        if (endpoint) {
            put(`/webhooks/${endpoint.uuid}`);
        } else {
            post('/webhooks');
        }
    }

    function toggle(name: string, checked: boolean) {
        setData('events', checked ? [...data.events, name] : data.events.filter((value) => value !== name));
    }

    return (
        <AppLayout title={endpoint ? t('Editar endpoint') : t('Crear endpoint')}>
            <form onSubmit={submit} className="grid max-w-xl gap-5">
                <TextField
                    label={t('Nombre')}
                    value={data.name}
                    onChange={(event) => setData('name', event.target.value)}
                    autoComplete="off"
                    required
                    hint={t('Cómo se llama esta integración en la lista. No viaja en el webhook.')}
                    error={errors.name}
                />
                <TextField
                    label={t('URL de destino')}
                    type="url"
                    value={data.url}
                    onChange={(event) => setData('url', event.target.value)}
                    autoComplete="off"
                    required
                    hint={t(
                        'Dónde se hace el POST. Tiene que ser https salvo en local: la firma protege la integridad, no la confidencialidad.',
                    )}
                    error={errors.url}
                />

                <fieldset className="grid gap-1" aria-describedby={eventsError ? 'events-error' : undefined}>
                    <legend className="mb-1 text-sm font-medium">{t('Eventos')}</legend>
                    {events.map(({ value, label }) => (
                        <CheckboxField
                            key={value}
                            label={value === '*' ? t(label) : `${value} — ${t(label)}`}
                            checked={data.events.includes(value)}
                            onChange={(event) => toggle(value, event.target.checked)}
                        />
                    ))}
                    {eventsError && (
                        <p id="events-error" className="text-sm text-danger">
                            {eventsError}
                        </p>
                    )}
                </fieldset>

                <CheckboxField
                    label={t('Activo')}
                    checked={data.active}
                    onChange={(event) => setData('active', event.target.checked)}
                    hint={t(
                        'Un endpoint apagado no acumula cola: al volver a encenderlo no recibirá lo que se perdió.',
                    )}
                    error={errors.active}
                />

                {!endpoint && (
                    <Alert title={t('El secreto se genera solo')}>
                        {t('Al guardar verás la clave con la que se firman las entregas. Se muestra una sola vez.')}
                    </Alert>
                )}

                <div className="flex gap-3">
                    <Button type="submit" disabled={processing}>
                        {t('Guardar')}
                    </Button>
                    <Link
                        href={endpoint ? `/webhooks/${endpoint.uuid}` : '/webhooks'}
                        className={buttonClass('secondary')}
                    >
                        {t('Cancelar')}
                    </Link>
                </div>
            </form>
        </AppLayout>
    );
}
