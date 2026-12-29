<script setup lang="ts">
import { computed } from 'vue';
import { type Document, fieldsOf, type SchemaField, typeName } from '@/lib/openapi';
import { useT } from '@/lib/t';

/** Un campo y, debajo, los del objeto que contiene. */
const { spec, field } = defineProps<{ spec: Document; field: SchemaField }>();

const t = useT();
const children = computed(() => fieldsOf(spec, field.schema, field.seen));
</script>

<template>
    <li class="grid gap-1.5">
        <p>
            <code class="font-medium">{{ field.name }}</code>
            {{ ' ' }}
            <span class="break-words text-kore-muted-fg">{{ typeName(spec, field.schema) }}</span>
            <span v-if="field.required"> · {{ t('obligatorio') }}</span>
            <span v-if="field.description" class="text-kore-muted-fg"> · {{ field.description }}</span>
        </p>
        <ul v-if="children.length > 0" class="grid gap-1.5 border-l border-kore-border pl-3">
            <OpenapiField v-for="child in children" :key="child.name" :spec="spec" :field="child" />
        </ul>
    </li>
</template>
