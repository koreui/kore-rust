import { usePage } from '@inertiajs/vue3';
import { computed } from 'vue';

/** Fecha y hora en el idioma y la zona de quien mira. */
export function useDateTime() {
    const page = usePage();
    const format = computed(
        () => new Intl.DateTimeFormat(page.props.locale, { dateStyle: 'medium', timeStyle: 'short' }),
    );

    return (value: string | null) => (value ? format.value.format(new Date(value)) : '—');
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
    const page = usePage();
    const format = computed(() => new Intl.RelativeTimeFormat(page.props.locale, { numeric: 'auto' }));

    return (value: string) => {
        const seconds = Math.round((new Date(value).getTime() - Date.now()) / 1000);
        const [unit, size] = units.find(([, size]) => Math.abs(seconds) >= size) ?? ['second', 1];

        return format.value.format(Math.trunc(seconds / size), unit);
    };
}
