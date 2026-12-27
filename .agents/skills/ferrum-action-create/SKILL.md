---
name: ferrum-action-create
description: Añade un caso de uso al actions.rs de un módulo. Úsalo cuando pidan una operación de negocio nueva (cancelar un pedido, reenviar una invitación) o mover lógica fuera de un handler.
---

# Añadir un caso de uso

Es una función de `src/modules/<dominio>/actions.rs`, no una clase (R1):

```rust
pub async fn cancel(actor: &User, mut order: Order) -> laravel::Result<Order> {
    if order.status == OrderStatus::Shipped {
        return Err(Conflict(lang::get!("Un pedido enviado no se puede cancelar.")).into());
    }

    update!(order { status: OrderStatus::Cancelled }).await?;

    Ok(order)
}
```

- El actor es un parámetro. No leas la sesión ni la petición, ni uses `abort` (R20): la llaman también la consola y los trabajos.
- Una regla que incumple un campo es `invalid!(campo => ...)`; un estado que no lo permite, `core::errors::Conflict`.
- La autorización va en la entrada o en el handler, con la policy (R25).
- Varias escrituras, en una transacción. Lo que llame a un tercero, en un trabajo (R22).
- Si a otros módulos les interesa, emite un evento de `events.rs`.
- La página y la API llaman a la misma función.

El test va en `tests/<dominio>.rs`, por HTTP: el camino normal, el rechazo y quién no puede. Cada texto nuevo, a `lang/en.json` (R33).
