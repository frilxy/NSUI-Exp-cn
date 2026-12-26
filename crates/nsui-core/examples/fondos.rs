//! Genera los fondos automáticos de una portada: fondos <salida> <portada> [título].
use nsui_core::fondo::{generar, Estilo};
use nsui_core::gfx::load_image;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let a: Vec<String> = std::env::args().collect();
    let leer = |i: usize| a.get(i).filter(|s| *s != "-").and_then(|p| std::fs::read(p).ok()).and_then(|b| load_image(&b).ok());
    let (p, t) = (leer(2), leer(3));
    for (n, area) in [("240x160", (80, 40, 240, 160)), ("160x144", (120, 48, 160, 144))] {
        for (e, id, _) in Estilo::TODOS {
            let mut i = generar(e, p.as_ref(), t.as_ref(), 0x2A5F_91C3, area);
            if let Some(t) = &t {
                let j = image::imageops::resize(t, area.2, area.3, image::imageops::FilterType::Nearest);
                image::imageops::replace(&mut i, &j, area.0 as i64, area.1 as i64);
            }
            i.save(format!("{}_{id}_{n}.png", a[1]))?;
        }
    }
    Ok(())
}
