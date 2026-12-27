import { useEffect, useRef, useState } from 'react';
import { SelectField, TextField } from '@/components/field';
import { useT } from '@/lib/t';

export interface PostalCode {
    postal_code: string;
    state: { code: string; name: string };
    municipality: string;
    city: string | null;
    settlements: { name: string; type: string }[];
}

interface Props {
    /** El código se encontró. Con una sola colonia, `settlement` ya viene elegida. */
    onResolved?: (address: PostalCode & { settlement: string | null }) => void;
    onSettlementSelected?: (settlement: string | null) => void;
}

/** Se pone dentro de un formulario de dirección. Necesita `MX_ENABLED` (`toggles.mx`). */
export function PostalCodeField({ onResolved, onSettlementSelected }: Props) {
    const t = useT();
    const request = useRef<AbortController>(null);
    const [postalCode, setPostalCode] = useState('');
    const [found, setFound] = useState<PostalCode | null>(null);
    const [settlement, setSettlement] = useState('');
    const [error, setError] = useState<string>();

    useEffect(() => () => request.current?.abort(), []);

    async function lookup(code: string) {
        // Las colonias del código anterior desaparecen antes de consultar el nuevo.
        request.current?.abort();
        setPostalCode(code);
        setFound(null);
        setSettlement('');
        setError(undefined);

        if (!/^\d{5}$/.test(code)) {
            return;
        }

        const controller = new AbortController();
        request.current = controller;

        try {
            const response = await fetch(`/mx/postal-codes/${code}`, {
                headers: { Accept: 'application/json' },
                signal: controller.signal,
            });

            if (response.status === 404) {
                setError(t('Ese código postal no está en el catálogo.'));
                return;
            }

            if (!response.ok) {
                throw new Error(`HTTP ${response.status}`);
            }

            const { data } = (await response.json()) as { data: PostalCode };
            const only = data.settlements.length === 1 ? data.settlements[0].name : null;

            setFound(data);
            setSettlement(only ?? '');
            onResolved?.({ ...data, settlement: only });
        } catch {
            if (!controller.signal.aborted) {
                setError(t('No se pudo consultar el código postal. Inténtalo de nuevo.'));
            }
        }
    }

    function select(name: string) {
        setSettlement(name);
        onSettlementSelected?.(name || null);
    }

    return (
        <div className="grid gap-4 sm:grid-cols-2">
            <TextField
                label={t('Código postal')}
                value={postalCode}
                onChange={(event) => void lookup(event.target.value.trim())}
                placeholder="01000"
                inputMode="numeric"
                maxLength={5}
                autoComplete="postal-code"
                error={error}
            />
            <SelectField
                label={t('Colonia')}
                value={settlement}
                onChange={(event) => select(event.target.value)}
                disabled={!found}
            >
                <option value="">{t('Elige una colonia')}</option>
                {found?.settlements.map(({ name, type }) => (
                    <option key={`${name}-${type}`} value={name}>
                        {type ? `${name} (${type})` : name}
                    </option>
                ))}
            </SelectField>

            {found && (
                <dl className="grid grid-cols-[auto_1fr] gap-x-2 text-sm text-muted sm:col-span-2">
                    <dt className="font-medium text-ink">{t('Municipio')}</dt>
                    <dd>{found.municipality}</dd>
                    <dt className="font-medium text-ink">{t('Entidad federativa')}</dt>
                    <dd>{found.state.name}</dd>
                    {found.city && (
                        <>
                            <dt className="font-medium text-ink">{t('Ciudad')}</dt>
                            <dd>{found.city}</dd>
                        </>
                    )}
                </dl>
            )}
        </div>
    );
}
