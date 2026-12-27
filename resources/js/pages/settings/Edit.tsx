import { router, useForm } from '@inertiajs/react';
import { RotateCcw } from 'lucide-react';
import type { SubmitEvent } from 'react';
import { Button } from '@/components/button';
import { Card } from '@/components/card';
import { CheckboxField, TextareaField, TextField } from '@/components/field';
import { AppLayout } from '@/layouts/app-layout';
import { useT } from '@/lib/t';
import type { SettingKind } from '@/types/generated/SettingKind';

type SettingValue = string | number | boolean | null;

interface Field {
    key: string;
    label: string;
    kind: SettingKind;
    required: boolean;
}

interface Props {
    fields: Field[];
    values: Record<string, SettingValue>;
}

const inputTypes = { string: 'text', email: 'email', int: 'number' };

export default function SettingsEdit({ fields, values }: Props) {
    const t = useT();
    const { data, setData, put, processing, errors } = useForm({ values });
    const messages: Record<string, string | undefined> = errors;

    function change(key: string, value: SettingValue) {
        setData((current) => ({ values: { ...current.values, [key]: value } }));
    }

    function submit(event: SubmitEvent) {
        event.preventDefault();
        put('/settings', { preserveScroll: true });
    }

    function reset(key: string) {
        router.delete(`/settings/${key}`, {
            preserveScroll: true,
            onSuccess: ({ props }) => change(key, (props as unknown as Props).values[key]),
        });
    }

    function control({ key, label, kind, required }: Field) {
        const value = data.values[key];
        const shared = { label: t(label), error: messages[key] };

        if (kind === 'bool') {
            return (
                <CheckboxField
                    {...shared}
                    checked={value === true}
                    onChange={(event) => change(key, event.target.checked)}
                />
            );
        }

        if (kind === 'text') {
            return (
                <TextareaField
                    {...shared}
                    required={required}
                    value={String(value ?? '')}
                    onChange={(event) => change(key, event.target.value)}
                />
            );
        }

        return (
            <TextField
                {...shared}
                type={inputTypes[kind]}
                required={required}
                value={String(value ?? '')}
                onChange={(event) => change(key, event.target.value)}
            />
        );
    }

    return (
        <AppLayout title={t('Ajustes')}>
            <form onSubmit={submit} className="max-w-2xl">
                <Card title={t('Ajustes de la instalación')}>
                    {fields.map((field) => (
                        <div key={field.key} className="grid grid-cols-[1fr_auto] items-start gap-2">
                            {control(field)}
                            <div className={field.kind === 'bool' ? undefined : 'pt-6.5'}>
                                <Button
                                    variant="secondary"
                                    aria-label={`${t('Restablecer')}: ${t(field.label)}`}
                                    title={t('Restablecer')}
                                    disabled={processing}
                                    onClick={() => reset(field.key)}
                                >
                                    <RotateCcw aria-hidden className="size-4" />
                                </Button>
                            </div>
                        </div>
                    ))}

                    <div className="flex justify-end">
                        <Button type="submit" disabled={processing}>
                            {t('Guardar')}
                        </Button>
                    </div>
                </Card>
            </form>
        </AppLayout>
    );
}
