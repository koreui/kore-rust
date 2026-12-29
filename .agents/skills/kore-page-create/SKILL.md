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
- Tras guardar: `inertia::flash("toast", ...)` y `redirect!`.

**En Vue**

- `<script setup lang="ts">` con las props tipadas en un `interface Props`. Las que se usan en el script se desestructuran de `defineProps`, que las mantiene reactivas; `usePage()` no se desestructura.
- `AppLayout` y los componentes de `resources/js/components` (R31); colores semánticos de `app.css`, en claro y en oscuro.
- Formularios con `useForm`, `v-model` y `TextField`, `SelectField`, `TextareaField` o `CheckboxField`, que pintan el error y enlazan la etiqueta. Dentro de un `<Form>` de Inertia el campo lleva `name` y `default-value`, sin `v-model`. Lo destructivo pasa por `ConfirmDialog`.
- Textos con `t('...')`, sin interpolar (R34), y su traducción en `lang/en.json` (R33).
- Un listado vacío usa `EmptyState`.
- Todo se alcanza con el teclado y tiene nombre accesible. Sin `data-testid` (R37).

**Para acabar**: entrada en `resources/js/lib/navigation.ts` con su permiso y su toggle; tests con y sin permiso (R36); `npm run check`, `npm run types:check` y `cargo run -- arch:check`.
