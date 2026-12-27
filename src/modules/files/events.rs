use laravel::event::Event;
use laravel::queue::Queueable;

/// Un archivo acaba de guardarse. Lleva el id y no el archivo: cuando corra un listener en cola
/// puede haber cambiado de disco o de tamaño.
#[derive(Event, Queueable)]
pub struct FileStored {
    pub file_id: u64,
    pub mime_type: Option<String>,
}
