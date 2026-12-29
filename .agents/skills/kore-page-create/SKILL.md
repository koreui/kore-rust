---
name: kore-page-create
description: Añade una pantalla de Inertia y Vue con su handler. Úsalo cuando pidan un listado, un formulario, un detalle o una página nueva.
---

# Añadir una pantalla

Referencias: `src/modules/users/pages.rs`, `resources/js/pages/users/Index.vue` y `Form.vue`.

**En Rust**

- El handler autoriza con la policy, pide los datos y devuelve `inertia::render("orders/Index", props! { ... })`. Nada de reglas de negocio (R4).
- Las props llegan al navegador: manda sólo los campos que la pantalla usa.
- Los permisos por fila van resueltos (`"can": { "update": ... }`).
- Tras guardar: `toast::success(lang::get!("..."))?` y `redirect!`.
- Un listado recibe `Query<TableQuery>` y ordena con `sorts_or`, sobre un enum cerrado.

**En Vue**

- `<script setup lang="ts">` con las props tipadas en un `interface Props`. Las que se usan en el script se desestructuran de `defineProps`, que las mantiene reactivas; `usePage()` no se desestructura.
- La interfaz es `@kore-ui/vue` (R31): antes de usar un componente, lee su guía en `node_modules/@kore-ui/vue/docs`. Colores, sólo los tokens `kore-*`.
- `defineOptions({ layout: AppLayout })` y `PageHeader` con el título y las acciones.
- Listados con `KoreDataTable` y `useTableVisit`. Un filtro no puede llamarse `q`, `sort`, `page` ni `per_page`.
- Formularios con `useForm`, `provideKoreErrors(() => form.errors)` y los campos de kore-ui con `v-model` y `name`. Lo destructivo pregunta antes con `useConfirm` o con el `confirm` de la acción.
- Textos con `t('...')`, sin interpolar (R34), y su traducción en `lang/en.json` (R33).
- Todo se alcanza con el teclado y tiene nombre accesible. Sin `data-testid` (R37).

**Para acabar**: entrada en `resources/js/lib/navigation.ts` con su permiso y su toggle; tests con y sin permiso (R36); `npm run check`, `npm run types:check` y `cargo run -- arch:check`.
