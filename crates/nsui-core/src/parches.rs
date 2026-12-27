//! Parches de ROM: IPS (y EBP), BPS, UPS, APS de GBA y xdelta (VCDIFF), sueltos o dentro de un
//! .zip. Escrito a partir de la descripción de cada formato; la lista de formatos y las
//! comprobaciones siguen a RomPatcher.js de Marc Robledo, el parchador de romhacking.net.
use crate::{Error, Result};

const EXTENSIONES: [&str; 8] = ["ips", "ebp", "bps", "ups", "aps", "xdelta", "vcdiff", "delta"];

fn malo(m: &str) -> Error {
    Error::Invalid(m.into())
}
fn danado() -> Error {
    malo("el parche está dañado o incompleto")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Formato {
    Ips,
    Bps,
    Ups,
    ApsGba,
    Vcdiff,
}

pub fn formato(p: &[u8]) -> Option<Formato> {
    if p.starts_with(b"PATCH") {
        Some(Formato::Ips)
    } else if p.starts_with(b"BPS1") {
        Some(Formato::Bps)
    } else if p.starts_with(b"UPS1") {
        Some(Formato::Ups)
    } else if p.starts_with(b"APS1") && !p.starts_with(b"APS10") {
        Some(Formato::ApsGba)
    } else if p.starts_with(&[0xD6, 0xC3, 0xC4]) {
        Some(Formato::Vcdiff)
    } else {
        None
    }
}

/// Parches que trae un archivo: (nombre, datos). Si es un .zip, los que haya adentro.
pub fn abrir(nombre: &str, datos: &[u8]) -> Result<Vec<(String, Vec<u8>)>> {
    if formato(datos).is_some() {
        return Ok(vec![(nombre.to_string(), datos.to_vec())]);
    }
    if !datos.starts_with(b"PK") {
        return Err(malo("no es un parche que conozca (IPS, BPS, UPS, APS de GBA o xdelta, también dentro de un .zip)"));
    }
    let zip = nsui_neo3ds::Zip::abrir(datos).map_err(|e| Error::Invalid(e.to_string()))?;
    let mut out = Vec::new();
    for n in zip.nombres() {
        let ext = n.rsplit('.').next().unwrap_or("").to_lowercase();
        if !EXTENSIONES.contains(&ext.as_str()) {
            continue;
        }
        if let Some(d) = zip.leer_ruta(&n).map_err(|e| Error::Invalid(e.to_string()))? {
            if formato(&d).is_some() {
                out.push((n.rsplit('/').next().unwrap_or(&n).to_string(), d));
            }
        }
    }
    if out.is_empty() {
        return Err(malo("ese .zip no trae ningún parche"));
    }
    Ok(out)
}

/// Aplica un parche y devuelve la ROM nueva.
pub fn aplicar(rom: &[u8], parche: &[u8]) -> Result<Vec<u8>> {
    match formato(parche) {
        Some(Formato::Ips) => {
            let mut r = rom.to_vec();
            crate::gba::apply_ips(&mut r, parche)?;
            Ok(r)
        }
        Some(Formato::Bps) => bps(rom, parche),
        Some(Formato::Ups) => ups(rom, parche),
        Some(Formato::ApsGba) => aps_gba(rom, parche),
        Some(Formato::Vcdiff) => vcdiff(rom, parche),
        None => Err(malo("no es un parche que conozca (IPS, BPS, UPS, APS de GBA o xdelta, también dentro de un .zip)")),
    }
}

/// Igual, pero si el parche no corresponde y la ROM de SNES trae la cabecera de copión
/// (512 bytes), se intenta sin ella: los parches con comprobación se hacen sobre la ROM limpia.
pub fn aplicar_snes(rom: &[u8], parche: &[u8]) -> Result<Vec<u8>> {
    aplicar(rom, parche).or_else(|e| {
        if rom.len() % 1024 == 512 && formato(parche) != Some(Formato::Ips) {
            aplicar(&rom[512..], parche).map_err(|_| e)
        } else {
            Err(e)
        }
    })
}

/// Lector con comprobación de límites.
struct L<'a> {
    d: &'a [u8],
    p: usize,
}
impl<'a> L<'a> {
    fn new(d: &'a [u8]) -> Self {
        L { d, p: 0 }
    }
    fn fin(&self) -> bool {
        self.p >= self.d.len()
    }
    fn u8(&mut self) -> Result<u8> {
        let b = *self.d.get(self.p).ok_or_else(danado)?;
        self.p += 1;
        Ok(b)
    }
    fn n(&mut self, n: usize) -> Result<&'a [u8]> {
        let f = self.p.checked_add(n).ok_or_else(danado)?;
        let s = self.d.get(self.p..f).ok_or_else(danado)?;
        self.p = f;
        Ok(s)
    }
    /// Número de BPS y UPS.
    fn num(&mut self) -> Result<usize> {
        let (mut v, mut k) = (0u64, 1u64);
        for _ in 0..9 {
            let x = self.u8()? as u64;
            v = v.checked_add((x & 0x7F).checked_mul(k).ok_or_else(danado)?).ok_or_else(danado)?;
            if x & 0x80 != 0 {
                return usize::try_from(v).map_err(|_| danado());
            }
            k <<= 7;
            v = v.checked_add(k).ok_or_else(danado)?;
        }
        Err(danado())
    }
    /// Número de VCDIFF (de más a menos significativo).
    fn vnum(&mut self) -> Result<usize> {
        let mut v = 0u64;
        for _ in 0..9 {
            let x = self.u8()? as u64;
            v = v << 7 | (x & 0x7F);
            if x & 0x80 == 0 {
                return usize::try_from(v).map_err(|_| danado());
            }
        }
        Err(danado())
    }
}

/// Tope para no llenar la memoria con un parche mal hecho.
const MAX_SALIDA: usize = 256 * 1024 * 1024;

fn le32(b: &[u8]) -> u32 {
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}
fn otra_rom(espera: u32, tiene: u32) -> Error {
    Error::Invalid(format!("este parche es para otra versión del juego: necesita la ROM con CRC32 {espera:08X} y la tuya es {tiene:08X}"))
}
fn ya_parchada() -> Error {
    malo("esta ROM ya tiene aplicado ese parche")
}

fn bps(rom: &[u8], p: &[u8]) -> Result<Vec<u8>> {
    if p.len() < 19 {
        return Err(danado());
    }
    let (cuerpo, pie) = p.split_at(p.len() - 12);
    let (cr, cs, cp) = (le32(pie), le32(&pie[4..]), le32(&pie[8..]));
    if crc32fast::hash(&p[..p.len() - 4]) != cp {
        return Err(danado());
    }
    let tiene = crc32fast::hash(rom);
    if tiene != cr {
        return Err(if tiene == cs { ya_parchada() } else { otra_rom(cr, tiene) });
    }
    let mut l = L { d: cuerpo, p: 4 };
    let (_, tam, meta) = (l.num()?, l.num()?, l.num()?);
    l.n(meta)?;
    if tam > MAX_SALIDA {
        return Err(danado());
    }
    let mut out: Vec<u8> = Vec::with_capacity(tam);
    let (mut po, mut pd) = (0i64, 0i64);
    let mover = |pos: &mut i64, l: &mut L| -> Result<()> {
        let v = l.num()? as i64;
        *pos += if v & 1 != 0 { -(v >> 1) } else { v >> 1 };
        if *pos < 0 { Err(danado()) } else { Ok(()) }
    };
    while !l.fin() {
        let v = l.num()?;
        let n = (v >> 2) + 1;
        if out.len() + n > tam {
            return Err(danado());
        }
        match v & 3 {
            0 => {
                let i = out.len();
                out.extend_from_slice(rom.get(i..i + n).ok_or_else(danado)?);
            }
            1 => out.extend_from_slice(l.n(n)?),
            2 => {
                mover(&mut po, &mut l)?;
                let i = po as usize;
                out.extend_from_slice(rom.get(i..i + n).ok_or_else(danado)?);
                po += n as i64;
            }
            _ => {
                mover(&mut pd, &mut l)?;
                for _ in 0..n {
                    let b = *out.get(pd as usize).ok_or_else(danado)?;
                    out.push(b);
                    pd += 1;
                }
            }
        }
    }
    if out.len() != tam || crc32fast::hash(&out) != cs {
        return Err(danado());
    }
    Ok(out)
}

fn ups(rom: &[u8], p: &[u8]) -> Result<Vec<u8>> {
    if p.len() < 18 {
        return Err(danado());
    }
    let (cuerpo, pie) = p.split_at(p.len() - 12);
    let (ca, cb, cp) = (le32(pie), le32(&pie[4..]), le32(&pie[8..]));
    if crc32fast::hash(&p[..p.len() - 4]) != cp {
        return Err(danado());
    }
    let tiene = crc32fast::hash(rom);
    if tiene != ca {
        // El formato es reversible: aplicarlo sobre la ROM ya parchada la devolvería a la original.
        return Err(if tiene == cb { ya_parchada() } else { otra_rom(ca, tiene) });
    }
    let mut l = L { d: cuerpo, p: 4 };
    let (_, tam) = (l.num()?, l.num()?);
    if tam > MAX_SALIDA {
        return Err(danado());
    }
    let mut out = rom.to_vec();
    out.resize(tam, 0);
    let mut i = 0usize;
    while !l.fin() {
        i = i.checked_add(l.num()?).ok_or_else(danado)?;
        loop {
            let x = l.u8()?;
            if let Some(b) = out.get_mut(i) {
                *b = x ^ rom.get(i).copied().unwrap_or(0);
            }
            i += 1;
            if x == 0 {
                break;
            }
        }
    }
    if crc32fast::hash(&out) != cb {
        return Err(danado());
    }
    Ok(out)
}

/// CRC-16/CCITT-FALSE, el de APS de GBA.
fn crc16(d: &[u8]) -> u16 {
    d.iter().fold(0xFFFF, |mut c, b| {
        c ^= (*b as u16) << 8;
        for _ in 0..8 {
            c = if c & 0x8000 != 0 { c << 1 ^ 0x1021 } else { c << 1 };
        }
        c
    })
}

fn aps_gba(rom: &[u8], p: &[u8]) -> Result<Vec<u8>> {
    const B: usize = 0x10000;
    let mut l = L { d: p, p: 4 };
    let (origen, tam) = (le32(l.n(4)?) as usize, le32(l.n(4)?) as usize);
    if tam > MAX_SALIDA {
        return Err(danado());
    }
    if rom.len() != origen {
        return Err(malo("este parche es para otra versión del juego: la ROM no mide lo que espera"));
    }
    let mut out = rom.to_vec();
    out.resize(tam.max(rom.len()), 0);
    while !l.fin() {
        let off = le32(l.n(4)?) as usize;
        let s = l.n(4)?;
        let (c1, c2) = (u16::from_le_bytes([s[0], s[1]]), u16::from_le_bytes([s[2], s[3]]));
        let x = l.n(B)?;
        let bloque: Vec<u8> = (0..B).map(|i| rom.get(off + i).copied().unwrap_or(0)).collect();
        if crc16(&bloque) != c1 {
            return Err(malo("este parche es para otra versión del juego: el contenido de la ROM no coincide"));
        }
        let nuevo: Vec<u8> = bloque.iter().zip(x).map(|(a, b)| a ^ b).collect();
        if crc16(&nuevo) != c2 {
            return Err(danado());
        }
        for (i, b) in nuevo.into_iter().enumerate() {
            if let Some(o) = out.get_mut(off + i) {
                *o = b;
            }
        }
    }
    out.truncate(tam);
    Ok(out)
}

/// VCDIFF (RFC 3284) sin compresión secundaria, con las extensiones de xdelta3.
fn vcdiff(rom: &[u8], p: &[u8]) -> Result<Vec<u8>> {
    // Tabla de códigos por defecto: (instrucción, tamaño, modo) x2. 0 nada, 1 ADD, 2 RUN, 3 COPY.
    let mut tabla: Vec<[(u8, usize, u8); 2]> = Vec::with_capacity(256);
    let nada = (0, 0, 0);
    tabla.push([(2, 0, 0), nada]);
    tabla.extend((0..18).map(|n| [(1, n, 0), nada]));
    for modo in 0..9 {
        tabla.push([(3, 0, modo), nada]);
        tabla.extend((4..19).map(|n| [(3, n, modo), nada]));
    }
    for modo in 0..6 {
        tabla.extend((1..5).flat_map(|a| (4..7).map(move |c| [(1, a, 0), (3, c, modo)])));
    }
    for modo in 6..9 {
        tabla.extend((1..5).map(|a| [(1, a, 0), (3, 4, modo)]));
    }
    tabla.extend((0..9).map(|modo| [(3, 4, modo), (1, 1, 0)]));

    let mut l = L { d: p, p: 3 };
    if l.u8()? != 0 {
        return Err(danado());
    }
    let ind = l.u8()?;
    if ind & 1 != 0 {
        return Err(malo("ese xdelta usa compresión secundaria, que no se admite; conviértelo a BPS"));
    }
    if ind & 2 != 0 {
        return Err(malo("ese xdelta usa una tabla propia, que no se admite; conviértelo a BPS"));
    }
    if ind & 4 != 0 {
        let n = l.vnum()?;
        l.n(n)?;
    }
    let mut out: Vec<u8> = Vec::new();
    while !l.fin() {
        let win = l.u8()?;
        let (fuente, tam_f, pos_f) = match win & 3 {
            0 => (&[][..], 0, 0),
            1 | 2 => {
                let (t, o) = (l.vnum()?, l.vnum()?);
                (if win & 1 != 0 { rom } else { &[][..] }, t, o)
            }
            _ => return Err(danado()),
        };
        let seg: Vec<u8> = if win & 2 != 0 {
            out.get(pos_f..pos_f.checked_add(tam_f).ok_or_else(danado)?).ok_or_else(danado)?.to_vec()
        } else {
            fuente
                .get(pos_f..pos_f.checked_add(tam_f).ok_or_else(danado)?)
                .ok_or_else(|| malo("este parche es para otra versión del juego: la ROM no mide lo que espera"))?
                .to_vec()
        };
        l.vnum()?;
        let tam = l.vnum()?;
        if out.len() + tam > MAX_SALIDA {
            return Err(danado());
        }
        if l.u8()? != 0 {
            return Err(malo("ese xdelta usa compresión secundaria, que no se admite; conviértelo a BPS"));
        }
        let (nd, ni, na) = (l.vnum()?, l.vnum()?, l.vnum()?);
        let adler = if win & 4 != 0 { Some(u32::from_be_bytes(l.n(4)?.try_into().unwrap())) } else { None };
        let (mut datos, mut inst, mut dirs) = (L::new(l.n(nd)?), L::new(l.n(ni)?), L::new(l.n(na)?));
        let (mut cerca, mut sig, mut igual) = ([0usize; 4], 0usize, vec![0usize; 768]);
        // `v` = segmento de origen seguido de lo que se va escribiendo.
        let mut v = seg;
        let fin = v.len() + tam;
        while !inst.fin() {
            for (tipo, n, modo) in tabla[inst.u8()? as usize] {
                if tipo == 0 {
                    continue;
                }
                let n = if n == 0 { inst.vnum()? } else { n };
                if v.len() + n > fin {
                    return Err(danado());
                }
                match tipo {
                    1 => v.extend_from_slice(datos.n(n)?),
                    2 => {
                        let b = datos.u8()?;
                        v.resize(v.len() + n, b);
                    }
                    _ => {
                        let aqui = v.len();
                        let dir = match modo {
                            0 => dirs.vnum()?,
                            1 => aqui.checked_sub(dirs.vnum()?).ok_or_else(danado)?,
                            2..=5 => cerca[modo as usize - 2].checked_add(dirs.vnum()?).ok_or_else(danado)?,
                            _ => igual[(modo as usize - 6) * 256 + dirs.u8()? as usize],
                        };
                        cerca[sig] = dir;
                        sig = (sig + 1) % 4;
                        igual[dir % 768] = dir;
                        for i in 0..n {
                            let b = *v.get(dir + i).ok_or_else(danado)?;
                            v.push(b);
                        }
                    }
                }
            }
        }
        if v.len() != fin {
            return Err(danado());
        }
        let nuevo = &v[fin - tam..];
        if let Some(a) = adler {
            let (mut x, mut y) = (1u32, 0u32);
            for b in nuevo {
                x = (x + *b as u32) % 65521;
                y = (y + x) % 65521;
            }
            if y << 16 | x != a {
                return Err(malo("este parche es para otra versión del juego: el contenido de la ROM no coincide"));
            }
        }
        out.extend_from_slice(nuevo);
    }
    Ok(out)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn num(mut v: u64) -> Vec<u8> {
        let mut o = vec![];
        loop {
            let x = (v & 0x7F) as u8;
            v >>= 7;
            if v == 0 {
                o.push(x | 0x80);
                return o;
            }
            o.push(x);
            v -= 1;
        }
    }
    fn cerrar(mut p: Vec<u8>, a: &[u8], b: &[u8]) -> Vec<u8> {
        p.extend(crc32fast::hash(a).to_le_bytes());
        p.extend(crc32fast::hash(b).to_le_bytes());
        let c = crc32fast::hash(&p);
        p.extend(c.to_le_bytes());
        p
    }
    fn rom() -> Vec<u8> {
        (0..1000u32).map(|i| (i * 7 % 251) as u8).collect()
    }

    #[test]
    fn bps_con_las_cuatro_acciones() {
        let r = rom();
        let mut esp = r[..300].to_vec();
        esp.extend([1, 2, 3, 4]);
        esp.extend(&r[500..700]);
        esp.extend([1, 2, 3, 4].repeat(5));
        let mut p = b"BPS1".to_vec();
        for v in [r.len(), esp.len(), 2] {
            p.extend(num(v as u64));
        }
        p.extend(b"{}");
        p.extend(num((299 << 2) | 0));
        p.extend(num((3 << 2) | 1));
        p.extend([1, 2, 3, 4]);
        p.extend(num((199 << 2) | 2));
        p.extend(num(500 << 1));
        p.extend(num((19 << 2) | 3));
        p.extend(num(300 << 1));
        // Los primeros 4 se copian de ahí; el resto son los que se van escribiendo (periodo 4… no: 300..320).
        let mut real = esp[..504].to_vec();
        for i in 0..20 {
            let b = real[300 + i];
            real.push(b);
        }
        let p = cerrar(p, &r, &real);
        assert_eq!(aplicar(&r, &p).unwrap(), real);
        assert!(aplicar(&real, &p).unwrap_err().to_string().contains("ya tiene aplicado"));
        assert!(aplicar(&r[1..], &p).unwrap_err().to_string().contains("otra versión"));
        let mut roto = p.clone();
        roto[20] ^= 1;
        assert!(aplicar(&r, &roto).unwrap_err().to_string().contains("dañado"));
        for n in 0..p.len() {
            assert!(aplicar(&r, &p[..n]).is_err());
        }
    }

    #[test]
    fn ups_que_agranda() {
        let r = rom();
        let mut b = r.clone();
        b[10] ^= 0x55;
        b[11] ^= 0x01;
        b.extend([9, 8, 7]);
        let mut p = b"UPS1".to_vec();
        p.extend(num(r.len() as u64));
        p.extend(num(b.len() as u64));
        p.extend(num(10));
        p.extend([0x55, 0x01, 0]);
        p.extend(num(1000 - 13));
        p.extend([9, 8, 7, 0]);
        let p = cerrar(p, &r, &b);
        assert_eq!(aplicar(&r, &p).unwrap(), b);
        assert!(aplicar(&b, &p).is_err());
    }

    #[test]
    fn vcdiff_basico() {
        // Hecho con xdelta3 -e -S none -A= (origen «hola mundo…», destino con un cambio y una repetición).
        assert_eq!(formato(&[0xD6, 0xC3, 0xC4, 0, 0]), Some(Formato::Vcdiff));
        let r = rom();
        // Ventana con origen completo: COPY 100 desde 0, ADD 3, RUN 6, COPY 50 desde 200 (modo 0).
        let inst = [19, 100, 4, 0, 6, 19, 50];
        let (datos, dirs) = ([7, 7, 9, 0xAA], [0, 0x81, 0x48]);
        let mut cuerpo = vec![0x81, 0x1F, 0];
        cuerpo.extend([datos.len() as u8, inst.len() as u8, dirs.len() as u8]);
        cuerpo.extend(datos);
        cuerpo.extend(inst);
        cuerpo.extend(dirs);
        let mut p = vec![0xD6, 0xC3, 0xC4, 0, 0, 1, 0x87, 0x68, 0];
        p.push(cuerpo.len() as u8);
        p.extend(cuerpo);
        let mut esp = r[..100].to_vec();
        esp.extend([7, 7, 9]);
        esp.extend([0xAA; 6]);
        esp.extend(&r[200..250]);
        assert_eq!(aplicar(&r, &p).unwrap(), esp);
        for n in 0..p.len() - 1 {
            let _ = aplicar(&r, &p[..n]);
        }
    }

    #[test]
    fn rechaza_lo_que_no_es_parche() {
        assert!(abrir("x.txt", b"hola").is_err());
        assert_eq!(abrir("a.ips", b"PATCHEOF").unwrap().len(), 1);
    }
}
