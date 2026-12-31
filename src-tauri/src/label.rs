use cairo::{Context, Filter, Format, ImageSurface, PdfSurface};
use std::error::Error;

// Portrait page in PDF points. The driver crops to the middle 96 of 120 dots.
const MM: f64 = 72.0 / 25.4;
use crate::geometry::{length_mm, DOTS_PER_MM, WIDTH};

pub fn document(pages: &[Vec<u8>], copies: u32) -> Result<Vec<u8>, Box<dyn Error>> {
    if pages.is_empty() || copies == 0 || pages.len() > 100 / copies as usize {
        return Err("E16: 1–100 etykiet na zadanie".into());
    }
    let pdf = PdfSurface::for_stream(
        15.0 * MM,
        length_mm(&pages[0])? as f64 * MM,
        Vec::<u8>::new(),
    )?;
    let ctx = Context::new(&pdf)?;
    ctx.translate(1.5 * MM, 0.0);
    ctx.scale(MM / 8.0, MM / 8.0);
    for page in pages {
        let mm = length_mm(page)?;
        pdf.set_size(15.0 * MM, mm as f64 * MM)?;
        let pixels: Vec<u8> = page.iter().flat_map(|&v| [v, v, v, v]).collect();
        let image = ImageSurface::create_for_data(
            pixels,
            Format::Rgb24,
            WIDTH as i32,
            (mm * DOTS_PER_MM) as i32,
            (WIDTH * 4) as i32,
        )?;
        ctx.set_source_surface(&image, 0., 0.)?;
        ctx.source().set_filter(Filter::Nearest);
        ctx.paint()?;
        ctx.show_page()?;
    }
    drop(ctx);
    let data = pdf.finish_output_stream().map_err(|e| e.to_string())?;
    Ok(*data.downcast::<Vec<u8>>().unwrap())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_invalid_jobs() {
        assert!(document(&[], 1).is_err());
        assert!(document(&[vec![0; 20]], 1).is_err());
        let pages = [vec![0; WIDTH * 80]];
        assert!(document(&pages, 0).is_err());
        assert!(document(&pages, 101).is_err());
    }
    #[test]
    fn media_limits() {
        for mm in [10, 23, 120] {
            assert_eq!(length_mm(&vec![0; WIDTH * mm * 8]), Ok(mm));
        }
        for dots in [79, 81, 961, 968] {
            assert!(length_mm(&vec![0; WIDTH * dots]).is_err());
        }
        assert!(length_mm(&vec![255; WIDTH * 80]).is_err());
    }
    #[test]
    fn proof() {
        let mut page = vec![255; WIDTH * 184];
        for row in page.chunks_mut(WIDTH).take(16) {
            row[..24].fill(0);
        }
        let data = document(&[page, vec![0; WIDTH * 80]], 1).unwrap();
        assert!(data.starts_with(b"%PDF-"));
        if let Some(path) = std::env::var_os("E16_TEST_PDF") {
            std::fs::write(path, data).unwrap();
        }
    }
}
