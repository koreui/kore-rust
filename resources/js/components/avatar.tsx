export function Avatar({ name, src }: { name: string; src?: string | null }) {
    if (src) {
        // Sin `max-w-none`, en una celda que se ajusta a su contenido la imagen encoge hasta desaparecer...
        return <img src={src} alt="" className="size-9 max-w-none shrink-0 rounded-full object-cover" />;
    }

    const initials = name
        .split(/\s+/)
        .slice(0, 2)
        .map((word) => word.charAt(0).toUpperCase())
        .join('');

    return (
        <span
            aria-hidden
            className="inline-flex size-9 shrink-0 items-center justify-center rounded-full bg-line text-xs font-semibold"
        >
            {initials}
        </span>
    );
}
