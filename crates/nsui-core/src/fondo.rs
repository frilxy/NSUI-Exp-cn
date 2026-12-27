//! Fondo automático de la pantalla superior: una imagen de 400×240 hecha con la portada o la
//! pantalla de título del juego, para llenar los bordes negros. Todo es determinista: el mismo
//! juego y el mismo estilo dan siempre la misma imagen.
use crate::gfx::RgbaImage;
use image::{imageops, Rgba};

pub const ANCHO: u32 = 400;
pub const ALTO: u32 = 240;

/// Rectángulo del juego en la pantalla superior: (x, y, ancho, alto).
pub type Area = (u32, u32, u32, u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Estilo {
    /// Portada en bloques de 8×8 con pocos colores.
    Pixel,
    /// Portada desenfocada y oscura.
    Desenfoque,
    /// Figuras de pixeles con los colores del juego.
    Patron,
    /// Portada y pantalla de título a los lados del juego.
    Lados,
}

impl Estilo {
    pub const TODOS: [(Estilo, &'static str, &'static str); 4] = [
        (Estilo::Pixel, "pixel", "Pixel"),
        (Estilo::Desenfoque, "desenfoque", "Portada desenfocada"),
        (Estilo::Patron, "patron", "Patrón con los colores del juego"),
        (Estilo::Lados, "lados", "Portada a los lados"),
    ];
    pub fn from_id(id: &str) -> Estilo {
        Self::TODOS.iter().find(|(_, i, _)| *i == id).map(|(e, _, _)| *e).unwrap_or(Estilo::Pixel)
    }
}

type C = [f32; 3];

fn lum(c: C) -> f32 {
    0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2]
}
fn mezcla(a: C, b: C, t: f32) -> C {
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t)
}
/// Saturación y brillo (1.0 = sin cambio).
fn ajustar(c: C, sat: f32, brillo: f32) -> C {
    let l = lum(c);
    c.map(|v| ((l + (v - l) * sat) * brillo).clamp(0.0, 255.0))
}
fn px(c: C) -> Rgba<u8> {
    Rgba([c[0].round() as u8, c[1].round() as u8, c[2].round() as u8, 255])
}
fn de(p: &Rgba<u8>) -> C {
    // Las transparencias se aplanan sobre negro.
    let a = p[3] as f32 / 255.0;
    [p[0] as f32 * a, p[1] as f32 * a, p[2] as f32 * a]
}
const BAYER: [[f32; 4]; 4] = [[0.0, 8.0, 2.0, 10.0], [12.0, 4.0, 14.0, 6.0], [3.0, 11.0, 1.0, 9.0], [15.0, 7.0, 13.0, 5.0]];
fn bayer(x: u32, y: u32) -> f32 {
    (BAYER[(y % 4) as usize][(x % 4) as usize] + 0.5) / 16.0 - 0.5
}

/// Recorta al centro para llenar `w`×`h`.
fn cubrir(img: &RgbaImage, w: u32, h: u32) -> RgbaImage {
    let (iw, ih) = (img.width().max(1), img.height().max(1));
    let (cw, ch) = if iw as u64 * h as u64 > ih as u64 * w as u64 {
        (((ih as u64 * w as u64) / h as u64).max(1) as u32, ih)
    } else {
        (iw, ((iw as u64 * h as u64) / w as u64).max(1) as u32)
    };
    let rec = imageops::crop_imm(img, (iw - cw) / 2, (ih - ch) / 2, cw, ch).to_image();
    imageops::resize(&rec, w, h, imageops::FilterType::Triangle)
}

/// Colores principales, del más oscuro al más claro, con su peso (k-medias, sin azar).
fn paleta(img: &RgbaImage, n: usize) -> Vec<(C, usize)> {
    let chica = imageops::resize(img, 40, 40, imageops::FilterType::Triangle);
    let mut pts: Vec<C> = chica.pixels().map(de).collect();
    pts.sort_by(|a, b| lum(*a).total_cmp(&lum(*b)));
    let mut cen: Vec<(C, usize)> = (0..n).map(|i| (pts[(2 * i + 1) * pts.len() / (2 * n)], 0)).collect();
    for _ in 0..10 {
        let mut suma = vec![([0f32; 3], 0usize); n];
        for p in &pts {
            let k = cercano(&cen, *p);
            (0..3).for_each(|i| suma[k].0[i] += p[i]);
            suma[k].1 += 1;
        }
        for (c, (s, m)) in cen.iter_mut().zip(suma) {
            c.1 = m;
            if m > 0 {
                c.0 = s.map(|v| v / m as f32);
            }
        }
    }
    cen.retain(|c| c.1 > 0);
    cen.sort_by(|a, b| lum(a.0).total_cmp(&lum(b.0)));
    cen
}
fn cercano(cen: &[(C, usize)], p: C) -> usize {
    let d = |c: C| (0..3).map(|i| (c[i] - p[i]) * (c[i] - p[i])).sum::<f32>();
    (0..cen.len()).min_by(|a, b| d(cen[*a].0).total_cmp(&d(cen[*b].0))).unwrap_or(0)
}
/// El color más vivo de la paleta (para el marco y las figuras).
fn acento(pal: &[(C, usize)]) -> C {
    let nota = |(c, n): &(C, usize)| {
        let (mx, mn) = (c.iter().cloned().fold(0.0, f32::max), c.iter().cloned().fold(255.0, f32::min));
        (mx - mn + 12.0) * (mx + 40.0) * (*n as f32).powf(0.35)
    };
    let c = pal.iter().max_by(|a, b| nota(a).total_cmp(&nota(b))).map(|p| p.0).unwrap_or([120.0, 120.0, 160.0]);
    let mx = c.iter().cloned().fold(1.0, f32::max);
    // Que siempre se note contra el fondo oscuro.
    if mx < 190.0 { c.map(|v| v * 190.0 / mx) } else { c }
}
fn paleta_por_numero(n: u32) -> Vec<(C, usize)> {
    let tono = (n % 360) as f32 / 60.0;
    let hsv = |t: f32, s: f32, v: f32| -> C {
        let f = |k: f32| {
            let k = (k + t) % 6.0;
            255.0 * (v - v * s * k.min(4.0 - k).clamp(0.0, 1.0))
        };
        [f(5.0), f(3.0), f(1.0)]
    };
    vec![(hsv(tono, 0.7, 0.25), 3), (hsv(tono, 0.75, 0.55), 2), (hsv((tono + 0.5) % 6.0, 0.6, 0.95), 1)]
}

/// Quita la franja con el nombre de la consola (a la izquierda) y las orillas de la caja.
fn sin_franja(img: &RgbaImage) -> RgbaImage {
    let (w, h) = (img.width() as f32, img.height() as f32);
    imageops::crop_imm(img, (w * 0.17) as u32, (h * 0.05) as u32, ((w * 0.78) as u32).max(1), ((h * 0.9) as u32).max(1)).to_image()
}

/// Qué tanto color tiene una imagen (las pantallas de título casi negras sacan poca nota).
fn colorido(img: &RgbaImage) -> f32 {
    let chica = imageops::resize(img, 32, 32, imageops::FilterType::Triangle);
    chica.pixels().map(de).map(|c| {
        let (mx, mn) = (c[0].max(c[1]).max(c[2]), c[0].min(c[1]).min(c[2]));
        (mx - mn) + if lum(c) < 22.0 { -30.0 } else { 0.0 }
    }).sum::<f32>() / 1024.0
}

/// Brillo para que el fondo no le gane al juego: `max` como tope, y promedio de `meta`.
fn brillo(img: &RgbaImage, max: f32, meta: f32) -> f32 {
    let prom = img.pixels().map(|p| lum(de(p))).sum::<f32>() / (img.width() * img.height()) as f32;
    (meta / prom.max(1.0)).min(max)
}

fn pixel(img: &RgbaImage) -> RgbaImage {
    const B: u32 = 8;
    let chica = cubrir(img, ANCHO / B, ALTO / B);
    let pal = paleta(&chica, 14);
    let b = brillo(&chica, 0.8, 70.0);
    let paso = 26.0;
    RgbaImage::from_fn(ANCHO, ALTO, |x, y| {
        let (bx, by) = (x / B, y / B);
        let c = de(chica.get_pixel(bx, by)).map(|v| v + bayer(bx, by) * paso);
        let q = ajustar(pal[cercano(&pal, c)].0, 1.3, b);
        // Relieve de cada bloque: luz arriba y a la izquierda, sombra abajo y a la derecha.
        let (ix, iy) = (x % B, y % B);
        let k = if ix == B - 1 || iy == B - 1 { 0.78 } else if ix == 0 || iy == 0 { 1.14 } else { 1.0 };
        px(q.map(|v| (v * k).min(255.0)))
    })
}

fn desenfoque(img: &RgbaImage) -> RgbaImage {
    let chica = imageops::blur(&cubrir(img, ANCHO / 4, ALTO / 4), 2.6);
    let b = brillo(&chica, 0.75, 66.0);
    let grande = imageops::resize(&chica, ANCHO, ALTO, imageops::FilterType::CatmullRom);
    RgbaImage::from_fn(ANCHO, ALTO, |x, y| {
        // Más oscuro hacia las orillas.
        let (dx, dy) = (x as f32 / 199.5 - 1.0, y as f32 / 119.5 - 1.0);
        px(ajustar(de(grande.get_pixel(x, y)), 1.35, b * (1.0 - 0.24 * (dx * dx + dy * dy) / 2.0)))
    })
}

/// Figuras de 9×9 (originales).
const FIGURAS: [[u16; 9]; 6] = [
    // cruceta
    [0b000111000, 0b000111000, 0b000111000, 0b111111111, 0b111101111, 0b111111111, 0b000111000, 0b000111000, 0b000111000],
    // rombo
    [0b000010000, 0b000111000, 0b001111100, 0b011101110, 0b111000111, 0b011101110, 0b001111100, 0b000111000, 0b000010000],
    // aro
    [0b001111100, 0b011111110, 0b111000111, 0b110000011, 0b110000011, 0b110000011, 0b111000111, 0b011111110, 0b001111100],
    // destello
    [0b000010000, 0b000010000, 0b000111000, 0b000111000, 0b111111111, 0b000111000, 0b000111000, 0b000010000, 0b000010000],
    // equis
    [0b110000011, 0b111000111, 0b011101110, 0b001111100, 0b000111000, 0b001111100, 0b011101110, 0b111000111, 0b110000011],
    // triángulo
    [0b000010000, 0b000111000, 0b000111000, 0b001101100, 0b001101100, 0b011000110, 0b011000110, 0b111111111, 0b111111111],
];

fn patron(pal: &[(C, usize)], numero: u32) -> RgbaImage {
    let ac = acento(pal);
    let peso: usize = pal.iter().map(|p| p.1).sum::<usize>().max(1);
    let medio = pal.iter().fold([0f32; 3], |s, (c, n)| [0, 1, 2].map(|i| s[i] + c[i] * *n as f32 / peso as f32));
    let base = mezcla(medio, ac, 0.35);
    let l = lum(base).max(1.0);
    let arriba = ajustar(base, 1.35, 78.0 / l);
    let abajo = ajustar(base, 1.35, 34.0 / l);
    let figs = [FIGURAS[(numero % 6) as usize], FIGURAS[((numero / 7) % 5 + 1 + numero % 6) as usize % 6]];
    let mut out = RgbaImage::from_fn(ANCHO, ALTO, |x, y| {
        // Degradado en escalones de 4 px con tramado, como en las consolas de la época.
        let t = (y / 4) as f32 / 59.0 + bayer(x / 2, y / 2) * 0.12;
        let t = (t * 7.0).round().clamp(0.0, 7.0) / 7.0;
        px(mezcla(arriba, abajo, t))
    });
    for fila in 0..8i32 {
        for col in -1..14i32 {
            let (x0, y0) = (col * 32 + if fila % 2 == 0 { 4 } else { 20 }, fila * 31 + 2);
            let par = (col + fila).rem_euclid(2) as usize;
            let fuerza = if par == 0 { 0.34 } else { 0.2 };
            for (j, linea) in figs[par].iter().enumerate() {
                for i in 0..9 {
                    if linea >> (8 - i) & 1 == 0 {
                        continue;
                    }
                    for (sx, sy, c, f) in [(2, 2, [0.0; 3], 0.35), (0, 0, ac, fuerza)] {
                        for (px2, py2) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                            let (x, y) = (x0 + i * 2 + px2 + sx, y0 + j as i32 * 2 + py2 + sy);
                            if x >= 0 && y >= 0 && x < ANCHO as i32 && y < ALTO as i32 {
                                let p = out.get_pixel_mut(x as u32, y as u32);
                                *p = px(mezcla(de(p), c, f));
                            }
                        }
                    }
                }
            }
        }
    }
    out
}

fn lados(fondo: &mut RgbaImage, izq: &RgbaImage, der: &RgbaImage, area: Area) {
    let margen = area.0; // el juego va centrado: los dos lados miden lo mismo
    if margen < 40 {
        return;
    }
    let caja = margen - 14;
    for (img, x0) in [(izq, 0), (der, area.0 + area.2)] {
        let k = (caja as f32 / img.width() as f32).min(200.0 / img.height() as f32);
        let (w, h) = (((img.width() as f32 * k) as u32).max(1), ((img.height() as f32 * k) as u32).max(1));
        let r = imageops::resize(img, w, h, imageops::FilterType::Lanczos3);
        let (x, y) = (x0 + (margen - w) / 2, (ALTO - h) / 2);
        for j in -1..h as i32 + 5 {
            for i in -1..w as i32 + 5 {
                let (px_, py_) = (x as i32 + i, y as i32 + j);
                if px_ < 0 || py_ < 0 || px_ >= ANCHO as i32 || py_ >= ALTO as i32 {
                    continue;
                }
                let dst = fondo.get_pixel_mut(px_ as u32, py_ as u32);
                if i >= 0 && j >= 0 && i < w as i32 && j < h as i32 {
                    *dst = px(de(r.get_pixel(i as u32, j as u32)));
                } else if i <= w as i32 && j <= h as i32 {
                    *dst = px([225.0; 3]);
                } else if i >= 3 && j >= 3 {
                    *dst = px(de(dst).map(|v| v * 0.45));
                }
            }
        }
    }
}

/// Sombra suave y marco de 2 px alrededor del juego.
fn marco(img: &mut RgbaImage, area: Area, ac: C) {
    let (x0, y0, x1, y1) = (area.0 as i32, area.1 as i32, (area.0 + area.2) as i32 - 1, (area.1 + area.3) as i32 - 1);
    for (x, y, p) in img.enumerate_pixels_mut() {
        let (x, y) = (x as i32, y as i32);
        let d = (x0 - x).max(x - x1).max(y0 - y).max(y - y1);
        let c = de(p);
        *p = px(match d {
            i32::MIN..=0 => c,
            1 => [10.0; 3],
            2 | 3 => mezcla(c, ac, 0.8),
            4 => [10.0; 3],
            5..=11 => c.map(|v| v * (0.45 + 0.08 * (d - 5) as f32)),
            _ => c,
        });
    }
}

/// Fondo completo (opaco) para un juego. `numero` (p. ej. el CRC de la ROM) elige las figuras
/// y los colores cuando no hay imágenes.
pub fn generar(estilo: Estilo, portada: Option<&RgbaImage>, titulo: Option<&RgbaImage>, numero: u32, area: Area) -> RgbaImage {
    let valida = |i: Option<&RgbaImage>| i.filter(|i| i.width() > 1 && i.height() > 1).cloned();
    let (p, t) = (valida(portada), valida(titulo));
    // Para el fondo se usa la más colorida de las dos.
    let recorte = p.as_ref().map(sin_franja);
    let principal = match (&recorte, &t) {
        (Some(a), Some(b)) => Some(if colorido(b) > colorido(a) { b.clone() } else { a.clone() }),
        (a, b) => a.clone().or_else(|| b.clone()),
    };
    let pal = principal.as_ref().map(|i| paleta(i, 8)).unwrap_or_else(|| paleta_por_numero(numero));
    let mut out = match (&principal, estilo) {
        (None, _) | (_, Estilo::Patron) => patron(&pal, numero),
        (Some(i), Estilo::Pixel) => pixel(i),
        (Some(i), _) => desenfoque(i),
    };
    if let (Some(i), Estilo::Lados) = (p.as_ref().or(t.as_ref()), estilo) {
        lados(&mut out, i, t.as_ref().unwrap_or(i), area);
    }
    marco(&mut out, area, acento(&pal));
    out
}

/// Paleta de Game Boy: fondo, objetos 0 y objetos 1, del tono más claro al más oscuro.
pub type Paleta = [[[u8; 3]; 4]; 3];

/// Filtro Oscuro por nivel (0 a 3): cuánto se oscurece el blanco, en %. Son valores que
/// también acepta la opción «Dark Filter Level» de Gambatte.
pub const FILTRO_LUZ: [u32; 4] = [0, 20, 35, 50];
/// Filtro Oscuro parejo (0 a 3): opacidad de la capa negra sobre el juego.
pub const FILTRO_CAPA: [u8; 4] = [0, 38, 71, 102];

/// Oscurece un color según su luminosidad (misma fórmula que Gambatte): el blanco baja mucho
/// y los tonos oscuros casi nada.
pub fn oscurecer(c: [u8; 3], nivel: u8) -> [u8; 3] {
    let luma = (0.2126 * c[0] as f32 + 0.7152 * c[1] as f32 + 0.0722 * c[2] as f32) / 255.0;
    let f = 1.0 - FILTRO_LUZ[nivel.min(3) as usize] as f32 * 0.01 * luma;
    c.map(|v| (v as f32 * f).round() as u8)
}

/// Cuatro tonos con el color de `c`, sin blanco puro.
fn escala(c: C) -> [[u8; 3]; 4] {
    [208.0, 142.0, 76.0, 24.0].map(|meta: f32| {
        let mx = c.iter().cloned().fold(1.0, f32::max);
        let k = (meta / lum(c).max(1.0)).min(255.0 / mx);
        let s = c.map(|v| v * k);
        let l = lum(s);
        let r = if l < meta { mezcla(s, [255.0; 3], (meta - l) / (255.0 - l)) } else { s };
        r.map(|v| v.round().clamp(0.0, 255.0) as u8)
    })
}

/// Paletas para un juego en blanco y negro con los colores de su portada: (id, paleta).
pub fn paletas_de_portada(img: &RgbaImage) -> Vec<(&'static str, Paleta)> {
    let pal = paleta(&sin_franja(img), 8);
    let a = acento(&pal);
    let tono = |c: C| {
        let (x, y) = (c[0] - 0.5 * (c[1] + c[2]), 0.866 * (c[1] - c[2]));
        y.atan2(x)
    };
    let viveza = |c: C| c.iter().cloned().fold(0.0, f32::max) - c.iter().cloned().fold(255.0, f32::min);
    let lejos = |c: C| {
        let d = (tono(c) - tono(a)).abs();
        d.min(std::f32::consts::TAU - d)
    };
    // Segundo color: el más vivo que se distinga del primero; si no hay, el complementario suave.
    let b = pal
        .iter()
        .map(|p| p.0)
        .filter(|c| viveza(*c) > 36.0 && lejos(*c) > 0.7)
        .max_by(|x, y| viveza(*x).total_cmp(&viveza(*y)))
        .unwrap_or_else(|| mezcla([255.0 - a[0], 255.0 - a[1], 255.0 - a[2]], [128.0; 3], 0.4));
    let (ea, eb) = (escala(a), escala(b));
    let dos = [ea[0], ea[1], eb[2], eb[3]];
    // En la de personajes, el escenario va apagado para que ellos resalten.
    let suave = escala(ajustar(a, 0.55, 1.0));
    vec![("portada", [ea; 3]), ("portada2", [dos; 3]), ("portada3", [suave, eb, ea])]
}

/// Deja el rectángulo del juego transparente (`capa` = 0) o con una capa negra encima.
pub fn abrir_hueco(img: &mut RgbaImage, area: Area, capa: u8) {
    for y in area.1..(area.1 + area.3).min(img.height()) {
        for x in area.0..(area.0 + area.2).min(img.width()) {
            img.put_pixel(x, y, Rgba([0, 0, 0, capa]));
        }
    }
}

/// Textura de 512×256 RGB565 en el orden de la GPU (bloques de 8×8 en curva Z, con la primera
/// fila de la imagen al final), lista para que la lea «mGBA directo».
pub fn textura_565(img: &RgbaImage) -> Vec<u8> {
    let (w, h) = (512usize, 256usize);
    let mut out = vec![0u8; w * h * 2];
    for (x, y, p) in img.enumerate_pixels() {
        if x as usize >= w || y as usize >= h {
            continue;
        }
        // Tramado: con 5-6 bits por color los degradados se ven a franjas.
        let c = de(p);
        let q = |v: f32, max: f32| (v / 255.0 * max + if v > 0.0 { bayer(x, y) } else { 0.0 } + 0.5).floor().clamp(0.0, max) as u16;
        let v = q(c[0], 31.0) << 11 | q(c[1], 63.0) << 5 | q(c[2], 31.0);
        let (x, y) = (x as usize, h - 1 - y as usize);
        let z = (0..3).fold(0, |z, b| z | (x >> b & 1) << (2 * b) | (y >> b & 1) << (2 * b + 1));
        let i = ((y / 8 * (w / 8) + x / 8) * 64 + z) * 2;
        out[i..i + 2].copy_from_slice(&v.to_le_bytes());
    }
    out
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn portada() -> RgbaImage {
        RgbaImage::from_fn(300, 420, |x, y| Rgba([(x * 255 / 300) as u8, (y * 255 / 420) as u8, 160, 255]))
    }

    #[test]
    fn todos_los_estilos_y_sin_imagenes() {
        let p = portada();
        for area in [(80, 40, 240, 160), (20, 0, 360, 240), (0, 0, 400, 240)] {
            for (e, _, _) in Estilo::TODOS {
                for (a, b) in [(Some(&p), None), (None, Some(&p)), (Some(&p), Some(&p)), (None, None)] {
                    let mut i = generar(e, a, b, 0x1234_5678, area);
                    assert_eq!(i.dimensions(), (400, 240));
                    assert!(i.pixels().all(|p| p[3] == 255));
                    assert_eq!(i, generar(e, a, b, 0x1234_5678, area));
                    abrir_hueco(&mut i, area, 0);
                    let huecos = i.pixels().filter(|p| p[3] == 0).count() as u32;
                    assert_eq!(huecos, area.2 * area.3);
                }
            }
        }
    }

    #[test]
    fn paletas_ordenadas_y_sin_blanco_puro() {
        for (_, p) in paletas_de_portada(&portada()) {
            for t in p {
                let l = t.map(|c| lum(c.map(|v| v as f32)));
                assert!(l.windows(2).all(|w| w[0] > w[1] + 30.0), "{l:?}");
                assert!(l[0] < 225.0);
            }
        }
        assert_eq!(oscurecer([255, 255, 255], 3), [128, 128, 128]);
        assert_eq!(oscurecer([0, 0, 0], 3), [0, 0, 0]);
        assert_eq!(oscurecer([200, 10, 90], 0), [200, 10, 90]);
    }

    #[test]
    fn textura_en_orden_de_la_gpu() {
        let mut i = RgbaImage::from_pixel(400, 240, Rgba([0, 0, 0, 255]));
        i.put_pixel(0, 0, Rgba([255, 255, 255, 255]));
        let t = textura_565(&i);
        assert_eq!(t.len(), 512 * 256 * 2);
        // Primera fila de la imagen = última fila de la textura (bloque de abajo, y = 7 → 42).
        let pos = (31 * 64 * 64 + 42) * 2;
        assert_eq!(&t[pos..pos + 2], &[0xFF, 0xFF]);
        assert_eq!(t.iter().filter(|b| **b != 0).count(), 2);
    }
}
