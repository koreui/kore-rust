import { Link, useForm } from '@inertiajs/react';
import type { SubmitEvent } from 'react';
import { Button, buttonClass } from '@/components/button';
import { Card } from '@/components/card';
import { CopyButton } from '@/components/copy-button';
import { SelectField, TextField } from '@/components/field';
import { AppLayout } from '@/layouts/app-layout';
import { useT } from '@/lib/t';
import type { Role, RoleChoice } from '@/types';

export default function Create({ roles, created }: { roles: RoleChoice[]; created: string | null }) {
    const t = useT();
    const { data, setData, transform, post, reset, processing, errors } = useForm({
        role: 'Usuario' as Role,
        max_uses: '',
        expires_at: '',
        note: '',
    });

    // `datetime-local` no lleva zona: se manda el instante según la de quien lo escribe.
    transform(({ role, max_uses, expires_at, note }) => ({
        role,
        max_uses: max_uses === '' ? null : Number(max_uses),
        expires_at: expires_at === '' ? null : new Date(expires_at).toISOString(),
        note: note === '' ? null : note,
    }));

    function submit(event: SubmitEvent) {
        event.preventDefault();
        post('/invitations', { onSuccess: () => reset() });
    }

    return (
        <AppLayout title={t('Nueva invitación')}>
            {created && (
                <Card
                    title={t('Código listo para repartir')}
                    description={t('Cópialo ahora: quien lo reciba lo escribirá al crear su cuenta.')}
                >
                    <div className="flex flex-wrap items-center gap-3">
                        <code className="text-lg font-semibold">{created}</code>
                        <CopyButton value={created} />
                    </div>
                    <Link href="/invitations" className="justify-self-start text-sm text-accent underline">
                        {t('Ver todas las invitaciones')}
                    </Link>
                </Card>
            )}

            <form onSubmit={submit} className="grid max-w-xl gap-5">
                <p className="text-sm text-muted">
                    {t('Quien use este código creará su cuenta con el rol que elijas aquí.')}
                </p>
                <SelectField
                    label={t('Rol de quien se registre')}
                    value={data.role}
                    onChange={(event) => setData('role', event.target.value as Role)}
                    error={errors.role}
                >
                    {roles.map(({ value, label }) => (
                        <option key={value} value={value}>
                            {t(label)}
                        </option>
                    ))}
                </SelectField>
                <div className="grid gap-5 sm:grid-cols-2">
                    <TextField
                        label={t('Límite de registros')}
                        type="number"
                        min={1}
                        max={10000}
                        value={data.max_uses}
                        onChange={(event) => setData('max_uses', event.target.value)}
                        hint={t('En blanco, sin límite.')}
                        error={errors.max_uses}
                    />
                    <TextField
                        label={t('Caduca el')}
                        type="datetime-local"
                        value={data.expires_at}
                        onChange={(event) => setData('expires_at', event.target.value)}
                        hint={t('En blanco, no caduca.')}
                        error={errors.expires_at}
                    />
                </div>
                <TextField
                    label={t('Nota')}
                    value={data.note}
                    onChange={(event) => setData('note', event.target.value)}
                    maxLength={255}
                    hint={t('Para qué es este código. Sólo lo ve quien gestiona las invitaciones.')}
                    error={errors.note}
                />
                <div className="flex gap-3">
                    <Button type="submit" disabled={processing}>
                        {t('Crear invitación')}
                    </Button>
                    <Link href="/invitations" className={buttonClass('secondary')}>
                        {t('Cancelar')}
                    </Link>
                </div>
            </form>
        </AppLayout>
    );
}
