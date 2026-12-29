import { computed, type InputHTMLAttributes, onMounted, type ShallowRef, useAttrs, useId } from 'vue';

export interface FieldProps {
    label: string;
    error?: string;
    hint?: string;
}

/** `autocomplete` es en Vue una unión que TypeScript no puede combinar con las props. */
export interface InputAttributes extends Pick<
    InputHTMLAttributes,
    | 'autocapitalize'
    | 'autofocus'
    | 'disabled'
    | 'inputmode'
    | 'max'
    | 'maxlength'
    | 'min'
    | 'name'
    | 'placeholder'
    | 'readonly'
    | 'required'
    | 'step'
    | 'type'
    | 'value'
> {
    autocomplete?: string;
}

/** Lo que comparten los campos: su nota, cómo se anuncia y el foco inicial. */
export function useField(props: FieldProps, control: Readonly<ShallowRef<HTMLElement | null>>) {
    const id = useId();
    const attrs = useAttrs();
    const note = computed(() => props.error ?? props.hint);

    // El atributo `autofocus` sólo actúa al cargar el documento, no al navegar con Inertia...
    onMounted(() => {
        if (attrs.autofocus !== undefined) {
            control.value?.focus();
        }
    });

    const attributes = computed(() => ({
        id,
        'aria-invalid': props.error ? true : undefined,
        'aria-describedby': note.value ? `${id}-note` : undefined,
        class: `min-h-10 w-full rounded-md border bg-surface px-3 text-sm ${props.error ? 'border-danger' : 'border-line'}`,
    }));

    return { id, attributes };
}

/**
 * Sin `v-model`, el campo es del formulario: atar un valor vacío borraría lo escrito en cada repintado.
 */
export function boundValue(value: string | number | undefined) {
    return value === undefined ? {} : { value };
}
