//! El latido demuestra que la agenda y los workers siguen vivos: la agenda apunta la hora en la
//! caché y encola un trabajo que hace lo mismo al ejecutarse.

use laravel::cache;
use laravel::prelude::*;
use laravel::queue::{Queueable, job};
use laravel::time::Timestamp;

#[derive(Clone, Copy)]
pub enum Heartbeat {
    Schedule,
    Queue,
}

impl Heartbeat {
    const fn key(self) -> &'static str {
        match self {
            Self::Schedule => "health:heartbeat:schedule",
            Self::Queue => "health:heartbeat:queue",
        }
    }

    pub async fn beat(self) -> laravel::Result<()> {
        cache::put(self.key(), laravel::now().timestamp(), 7.days()).await
    }

    pub async fn last(self) -> laravel::Result<Option<Timestamp>> {
        cache::get(self.key()).await
    }
}

#[derive(Queueable)]
pub struct QueueHeartbeat {}

#[job]
impl QueueHeartbeat {
    async fn handle(self) -> laravel::Result<()> {
        Heartbeat::Queue.beat().await
    }
}
