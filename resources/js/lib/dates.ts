import { usePage } from '@inertiajs/react';

/** Fecha y hora en el idioma y la zona de quien mira. */
export function useDateTime() {
    const { locale } = usePage().props;
    const format = new Intl.DateTimeFormat(locale, { dateStyle: 'medium', timeStyle: 'short' });

    return (value: string | null) => (value ? format.format(new Date(value)) : '—');
}

const units = [
    ['year', 31_536_000],
    ['month', 2_592_000],
    ['week', 604_800],
    ['day', 86_400],
    ['hour', 3_600],
    ['minute', 60],
] as const;

/** «hace 3 horas», en el idioma de quien mira. */
export function useRelativeTime() {
    const { locale } = usePage().props;
    const format = new Intl.RelativeTimeFormat(locale, { numeric: 'auto' });

    return (value: string) => {
        const seconds = Math.round((new Date(value).getTime() - Date.now()) / 1000);
        const [unit, size] = units.find(([, size]) => Math.abs(seconds) >= size) ?? ['second', 1];

        return format.format(Math.trunc(seconds / size), unit);
    };
}
