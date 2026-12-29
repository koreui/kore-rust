<script setup lang="ts">
import { computed } from 'vue';
import Badge from '@/components/Badge.vue';
import OpenapiField from '@/components/OpenapiField.vue';
import { type Document, fieldsOf, type Operation } from '@/lib/openapi';
import { useT } from '@/lib/t';

const methodColors = {
    get: 'success',
    post: 'accent',
    put: 'warning',
    patch: 'warning',
    delete: 'danger',
} as const;

const { spec, operation } = defineProps<{ spec: Document; operation: Operation }>();

const t = useT();
const body = computed(() => (operation.body ? fieldsOf(spec, operation.body) : []));
const responses = computed(() =>
    operation.responses.map(({ status, description, schema }) => ({
        status,
        description,
        fields: schema ? fieldsOf(spec, schema) : [],
    })),
);
</script>

<template>
    <details class="min-w-0 rounded-lg border border-line bg-surface">
        <summary class="flex min-h-11 cursor-pointer flex-wrap items-center gap-x-3 gap-y-1 px-4 py-2">
            <Badge :color="methodColors[operation.method]">{{ operation.method.toUpperCase() }}</Badge>
            <code class="text-sm break-all">{{ operation.path }}</code>
            <span class="text-sm text-muted">{{ operation.summary }}</span>
        </summary>

        <div class="grid grid-cols-1 gap-5 border-t border-line p-4 text-sm">
            <p v-if="operation.description">{{ operation.description }}</p>
            <p v-if="operation.isPublic" class="text-muted">{{ t('No necesita token.') }}</p>

            <div v-if="operation.parameters.length > 0" class="grid gap-2">
                <h3 class="font-medium">{{ t('Parámetros') }}</h3>
                <ul class="grid gap-1.5">
                    <OpenapiField
                        v-for="{ name, schema = {}, required, description } in operation.parameters"
                        :key="name"
                        :spec="spec"
                        :field="{ name, schema, required, description }"
                    />
                </ul>
            </div>

            <div v-if="operation.body" class="grid gap-2">
                <h3 class="font-medium">{{ t('Cuerpo') }}</h3>
                <ul v-if="body.length > 0" class="grid gap-1.5 border-l border-line pl-3">
                    <OpenapiField v-for="field in body" :key="field.name" :spec="spec" :field="field" />
                </ul>
            </div>

            <div class="grid gap-2">
                <h3 class="font-medium">{{ t('Respuestas') }}</h3>
                <details v-for="{ status, description, fields } in responses" :key="status">
                    <summary class="cursor-pointer py-1">
                        <code>{{ status }}</code> <span class="text-muted">{{ description }}</span>
                    </summary>
                    <ul v-if="fields.length > 0" class="grid gap-1.5 border-l border-line pl-3">
                        <OpenapiField v-for="field in fields" :key="field.name" :spec="spec" :field="field" />
                    </ul>
                </details>
            </div>
        </div>
    </details>
</template>
