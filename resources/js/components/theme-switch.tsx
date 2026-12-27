import { Monitor, Moon, Sun } from 'lucide-react';
import { useState } from 'react';
import { useT } from '@/lib/t';

const options = [
    { value: 'light', label: 'Claro', icon: Sun },
    { value: 'dark', label: 'Oscuro', icon: Moon },
    { value: 'system', label: 'Sistema', icon: Monitor },
] as const;

type Theme = (typeof options)[number]['value'];

function current(): Theme {
    const stored = typeof localStorage === 'undefined' ? null : localStorage.getItem('theme');

    return stored === 'light' || stored === 'dark' ? stored : 'system';
}

export function ThemeSwitch() {
    const t = useT();
    const [theme, setTheme] = useState<Theme>(current);

    function choose(value: Theme) {
        if (value === 'system') {
            localStorage.removeItem('theme');
        } else {
            localStorage.setItem('theme', value);
        }

        document.documentElement.style.colorScheme = value === 'system' ? '' : value;
        setTheme(value);
    }

    return (
        <div role="group" aria-label={t('Tema')} className="flex gap-1">
            {options.map(({ value, label, icon: Icon }) => (
                <button
                    key={value}
                    type="button"
                    title={t(label)}
                    aria-label={t(label)}
                    aria-pressed={theme === value}
                    onClick={() => choose(value)}
                    className="inline-flex size-9 cursor-pointer items-center justify-center rounded-md text-muted hover:text-ink aria-pressed:bg-line aria-pressed:text-ink"
                >
                    <Icon aria-hidden className="size-4" />
                </button>
            ))}
        </div>
    );
}
