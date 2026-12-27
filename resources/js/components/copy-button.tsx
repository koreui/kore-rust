import { Check, Copy } from 'lucide-react';
import { useState } from 'react';
import { Button } from '@/components/button';
import { useT } from '@/lib/t';

export function CopyButton({ value }: { value: string }) {
    const t = useT();
    const [copied, setCopied] = useState(false);

    async function copy() {
        await navigator.clipboard.writeText(value);
        setCopied(true);
        setTimeout(() => setCopied(false), 2000);
    }

    return (
        <Button variant="secondary" onClick={() => void copy()}>
            {copied ? <Check aria-hidden className="mr-2 size-4" /> : <Copy aria-hidden className="mr-2 size-4" />}
            {copied ? t('Copiado') : t('Copiar')}
        </Button>
    );
}
