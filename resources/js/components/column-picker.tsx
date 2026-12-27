import { Columns3 } from 'lucide-react';
import { useState } from 'react';
import { buttonClass } from '@/components/button';
import { useT } from '@/lib/t';

/** Las columnas que el usuario oculta en una tabla, recordadas en este navegador. */
export function useColumns<Column extends string>(table: string) {
    const key = `columns.${table}`;
    const [hidden, setHidden] = useState<string[]>(() => {
        const stored = typeof localStorage === 'undefined' ? null : localStorage.getItem(key);

        return stored ? stored.split(',') : [];
    });

    function toggle(column: Column) {
        const next = hidden.includes(column) ? hidden.filter((other) => other !== column) : [...hidden, column];

        localStorage.setItem(key, next.join(','));
        setHidden(next);
    }

    return { shown: (column: Column) => !hidden.includes(column), toggle };
}

interface Props<Column extends string> {
    columns: { column: Column; label: string }[];
    shown: (column: Column) => boolean;
    toggle: (column: Column) => void;
}

export function ColumnPicker<Column extends string>({ columns, shown, toggle }: Props<Column>) {
    const t = useT();

    return (
        <details className="relative justify-self-end">
            <summary className={`${buttonClass('secondary')} list-none gap-2`}>
                <Columns3 aria-hidden className="size-4" />
                {t('Columnas')}
            </summary>

            <fieldset className="absolute right-0 z-10 mt-1 grid min-w-48 gap-1 rounded-md border border-line bg-surface p-2 text-sm shadow-lg">
                <legend className="sr-only">{t('Columnas')}</legend>
                {columns.map(({ column, label }) => (
                    <label
                        key={column}
                        className="flex min-h-9 cursor-pointer items-center gap-2 rounded px-2 hover:bg-line"
                    >
                        <input type="checkbox" checked={shown(column)} onChange={() => toggle(column)} />
                        {label}
                    </label>
                ))}
            </fieldset>
        </details>
    );
}
