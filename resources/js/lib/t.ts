import { usePage } from '@inertiajs/vue3';
import en from '../../../lang/en.json';

const dictionary = en as Record<string, unknown>;

/** El español es el idioma fuente; `lang/en.json` guarda las traducciones, igual que en Rust. */
export function useT() {
    const page = usePage();

    return (text: string, values: Record<string, string | number> = {}) => {
        const translated = page.props.locale.startsWith('en') ? dictionary[text] : undefined;

        const template = typeof translated === 'string' && translated !== '' ? translated : text;

        // El nombre entero de una vez: `:to` no debe tocar `:total`, ni un valor contener otro marcador.
        return template.replace(/:(\w+)/g, (marker, name: string) => String(values[name] ?? marker));
    };
}
