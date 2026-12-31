pub const WIDTH: usize = 96;
pub const DOTS_PER_MM: usize = 8;

pub fn length_mm(page: &[u8]) -> Result<usize, &'static str> {
    let mm = page.len() / (WIDTH * DOTS_PER_MM);
    if !(10..=120).contains(&mm) || page.len() != WIDTH * DOTS_PER_MM * mm {
        return Err("E16: nieprawidłowy format rastra");
    }
    if page.iter().all(|&pixel| pixel == 255) {
        return Err("E16: pusta etykieta");
    }
    Ok(mm)
}
