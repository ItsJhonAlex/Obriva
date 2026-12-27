use iced::window;

const ICON_PNG: &[u8] = include_bytes!("../../../assets/obriva.png");

/// Decode the embedded Obriva PNG into an iced window icon.
pub fn window_icon() -> Option<window::Icon> {
    let image = image::load_from_memory(ICON_PNG).ok()?.to_rgba8();
    let (width, height) = image.dimensions();
    window::icon::from_rgba(image.into_raw(), width, height).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_png_decodes_to_a_square_rgba_icon() {
        let icon = window_icon().expect("assets/obriva.png should decode");
        let (rgba, size) = icon.into_raw();

        assert_eq!(size.width, 256);
        assert_eq!(size.height, 256);
        assert_eq!(rgba.len(), 256 * 256 * 4);
        assert!(rgba.as_chunks::<4>().0.iter().any(|pixel| pixel[3] > 0));
    }
}
