import { usePage } from '@inertiajs/react';
import en from '../../../lang/en.json';

const dictionary = en as Record<string, unknown>;

/** El español es el idioma fuente; `lang/en.json` guarda las traducciones, igual que en Rust. */
export function useT() {
    const { locale } = usePage().props;

    return (text: string, values: Record<string, string | number> = {}) => {
        const translated = locale.startsWith('en') ? dictionary[text] : undefined;

        const template = typeof translated === 'string' && translated !== '' ? translated : text;

        // El nombre entero de una vez: `:to` no debe tocar `:total`, ni un valor contener otro marcador.
        return template.replace(/:(\w+)/g, (marker, name: string) => String(values[name] ?? marker));
    };
}
