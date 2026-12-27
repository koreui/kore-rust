use ferrum_files::Thumbnail;

/// La colección de las fotos de perfil.
pub const AVATARS: &str = "avatar";
/// La miniatura con la que se muestran.
pub const AVATAR_THUMBNAIL: &str = "small";

/// El doble de lo que ocupa en la ficha, para pantallas de alta densidad.
pub fn avatar_thumbnail() -> Thumbnail {
    Thumbnail::cover(AVATAR_THUMBNAIL, 112, 112)
}
