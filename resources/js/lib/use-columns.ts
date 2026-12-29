import { ref } from 'vue';

/** Las columnas que el usuario oculta en una tabla, recordadas en este navegador. */
export function useColumns<Column extends string>(table: string) {
    const key = `columns.${table}`;
    const stored = typeof localStorage === 'undefined' ? null : localStorage.getItem(key);
    const hidden = ref<string[]>(stored ? stored.split(',') : []);

    function toggle(column: Column) {
        hidden.value = hidden.value.includes(column)
            ? hidden.value.filter((other) => other !== column)
            : [...hidden.value, column];

        localStorage.setItem(key, hidden.value.join(','));
    }

    return { shown: (column: Column) => !hidden.value.includes(column), toggle };
}
