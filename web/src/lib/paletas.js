// Paletas para juegos de Game Boy en blanco y negro: colección, vista previa y lectura de códigos.
import { GBC, SGB, POR_JUEGO_GBC, POR_JUEGO_SGB, tonosDe } from './paletas-datos.js';
import { ES_ESCRITORIO, invocar } from './escritorio.js';
import { t } from './i18n.svelte.js';

/** 12 colores seguidos (o 4) → [fondo, objetos 0, objetos 1], cada uno de 4 tonos. */
function partir(hex) {
  const c = hex.match(/.{6}/g).map((x) => '#' + x);
  return c.length === 4 ? [c, c, c] : [c.slice(0, 4), c.slice(4, 8), c.slice(8, 12)];
}
const pal = (nombre, hex, grupo) => ({ nombre, tonos: partir(hex), grupo });

export const GRISES = partir('ffffffaaaaaa555555000000');

/** Colección fija, por grupos. `nombre` es una clave de traducción. */
export const COLECCION = [
  // Sin blancos puros ni negros puros: pensadas para jugar mucho rato.
  pal('Papel cálido', 'e0d3b4b39e7a6b5a452b241e', 'suaves'),
  pal('Ámbar', 'dbb06aaa7534643f1d23160d', 'suaves'),
  pal('Bosque', 'c2ccA08a9c6b4a5f44182219'.toLowerCase(), 'suaves'),
  pal('Océano', 'b3cbd07496a83a566d13202e', 'suaves'),
  pal('Lavanda', 'cfc4da9a88b0584a75201a31', 'suaves'),
  pal('Terracota', 'dcbfa6b5816a704439261613', 'suaves'),
  pal('Rosa viejo', 'dcc2c2b48a90704e5c281a24', 'suaves'),
  pal('Niebla', 'c9cdca8f97974f585d1a1f24', 'suaves'),
  pal('Noche (invertida)', '14181f3a4453748094b9c2cb', 'suaves'),
  pal('Brasa (invertida)', '1a120f4a2e22955a37d9a066', 'suaves'),
  // Pantallas de las consolas originales.
  pal('Game Boy original (verde)', '9bbc0f8bac0f306230' + '0f380f', 'consolas'),
  pal('Game Boy Pocket', 'a7b19a86927c535f492a3325', 'consolas'),
  pal('Game Boy Light', '01cbdf01b6d5269bad00778d', 'consolas'),
  ...GBC.map(([n, p]) => ({ nombre: n, tonos: partir(tonosDe(p)), grupo: 'gbc' })),
  ...SGB.map(([n, p]) => ({ nombre: n, tonos: partir(tonosDe(p)), grupo: 'sgb' })),
];
export const GRUPOS = [
  ['juego', 'Para este juego'], ['suaves', 'Suaves para la vista'], ['consolas', 'Pantallas originales'],
  ['gbc', 'Game Boy Color'], ['sgb', 'Super Game Boy'], ['mias', 'Mis paletas'],
];

/** Título interno de una ROM de Game Boy. */
export function tituloInterno(rom) {
  if (!rom || rom.length < 0x150) return '';
  let s = '';
  for (let i = 0x134; i < 0x144 && rom[i]; i++) {
    if (rom[i] < 0x80) s += String.fromCharCode(rom[i]);
  }
  return s.trim();
}

/** Las que le corresponden a este juego: colores de la portada y las que le dio Nintendo. */
export function paletasDelJuego(rom, dePortada) {
  const nombres = { portada: 'Colores de la portada', portada2: 'Portada, dos colores', portada3: 'Portada, fondo y personajes' };
  const out = dePortada.map((p) => ({ nombre: nombres[p.id], tonos: p.tonos, grupo: 'juego' }));
  const titulo = tituloInterno(rom);
  if (POR_JUEGO_GBC[titulo]) out.push({ nombre: 'La de Nintendo en Game Boy Color', tonos: partir(tonosDe(POR_JUEGO_GBC[titulo])), grupo: 'juego' });
  if (POR_JUEGO_SGB[titulo]) out.push({ nombre: 'La de Nintendo en Super Game Boy', tonos: partir(tonosDe(POR_JUEGO_SGB[titulo])), grupo: 'juego' });
  return out;
}

const rgb = (h) => [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16));
const luma = ([r, g, b]) => (0.2126 * r + 0.7152 * g + 0.0722 * b) / 255;

const FILTRO_LUZ = [0, 20, 35, 50];
/** Filtro Oscuro según la luz (igual que en el motor y en Gambatte). */
export function oscurecer(c, nivel) {
  const f = 1 - (FILTRO_LUZ[nivel] ?? 0) * 0.01 * luma(c);
  return c.map((v) => Math.round(v * f));
}

/** Imagen (captura o título) → índice de tono 0-3 por pixel, del más claro al más oscuro. */
export async function leerTonos(bytes) {
  const bm = await createImageBitmap(new Blob([bytes]));
  const c = new OffscreenCanvas(bm.width, bm.height);
  const g = c.getContext('2d');
  g.drawImage(bm, 0, 0);
  const d = g.getImageData(0, 0, bm.width, bm.height).data;
  const l = new Float32Array(d.length / 4);
  let min = 1, max = 0;
  for (let i = 0; i < l.length; i++) {
    l[i] = luma([d[i * 4], d[i * 4 + 1], d[i * 4 + 2]]);
    if (l[i] < min) min = l[i];
    if (l[i] > max) max = l[i];
  }
  // Las de libretro traen los 4 grises exactos; las demás se reparten en 4 niveles.
  const exacta = l.every((v) => Math.abs(v * 3 - Math.round(v * 3)) < 0.02);
  const [a, b] = exacta ? [0, 1] : [min, Math.max(max, min + 0.01)];
  const tonos = Uint8Array.from(l, (v) => 3 - Math.max(0, Math.min(3, Math.round(((v - a) / (b - a)) * 3))));
  return { w: bm.width, h: bm.height, tonos };
}

/** Pinta los tonos con una paleta de 4 colores (con el filtro ya aplicado). */
export function colorear(img, colores, nivel = 0) {
  const c = colores.map((h) => oscurecer(rgb(h), nivel));
  const out = new ImageData(img.w, img.h);
  for (let i = 0; i < img.tonos.length; i++) {
    const p = c[img.tonos[i]];
    out.data.set([p[0], p[1], p[2], 255], i * 4);
  }
  return out;
}

/** Filtro según la luz sobre una imagen a color. */
export function filtrar(ctx, x, y, w, h, nivel) {
  if (!nivel) return;
  const d = ctx.getImageData(x, y, w, h);
  for (let i = 0; i < d.data.length; i += 4) {
    const p = oscurecer([d.data[i], d.data[i + 1], d.data[i + 2]], nivel);
    d.data[i] = p[0]; d.data[i + 1] = p[1]; d.data[i + 2] = p[2];
  }
  ctx.putImageData(d, x, y);
}

/** Luminancia relativa (WCAG), para medir contraste y deslumbramiento. */
function relativa(c) {
  const [r, g, b] = c.map((v) => (v / 255 <= 0.04045 ? v / 255 / 12.92 : ((v / 255 + 0.055) / 1.055) ** 2.4));
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}
/** ¿Cansa la vista o cuesta leer? 'brillante' | 'pareja' | ''. */
export function revisar(colores, nivel = 0) {
  const l = colores.map((h) => relativa(oscurecer(rgb(h), nivel)));
  const razon = (a, b) => (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
  if (razon(l[0], l[3]) < 4 || l.slice(1).some((v, i) => razon(v, l[i]) < 1.15)) return 'pareja';
  return Math.max(...l) > 0.75 ? 'brillante' : '';
}

const valido = (h) => /^#?[0-9a-f]{6}$/i.test(h);
/** Lista de colores → 4 tonos del más claro al más oscuro (si hay más, se reparten). */
export function aCuatro(lista) {
  const c = [...new Set(lista.map((h) => '#' + h.replace('#', '').toLowerCase()))];
  if (c.length < 4) return null;
  c.sort((a, b) => luma(rgb(b)) - luma(rgb(a)));
  return [0, 1, 2, 3].map((i) => c[Math.round((i * (c.length - 1)) / 3)]);
}
/** Lee códigos pegados o un archivo .hex, .gpl, .pal (JASC) o .txt (Paint.NET). */
export function leerCodigos(texto) {
  const s = texto.replace(/\r/g, '');
  if (/^(JASC-PAL|GIMP Palette)/.test(s)) {
    const filas = [...s.matchAll(/^\s*(\d{1,3})\s+(\d{1,3})\s+(\d{1,3})(?:\s|$)/gm)];
    return aCuatro(filas.map((m) => [m[1], m[2], m[3]].map((v) => Math.min(255, +v).toString(16).padStart(2, '0')).join('')));
  }
  const limpio = s.replace(/^;.*$/gm, '');
  // Paint.NET guarda AARRGGBB.
  const ocho = limpio.match(/\b[0-9a-f]{8}\b/gi);
  const seis = limpio.match(/(?<![0-9a-z])#?[0-9a-f]{6}(?![0-9a-z])/gi);
  const lista = seis ?? ocho?.map((x) => x.slice(2)) ?? [];
  return aCuatro(lista.filter(valido));
}

/** Nombre de la paleta en un enlace de Lospec, o ''. */
export const slugLospec = (texto) => texto.trim().match(/^(?:https?:\/\/)?(?:www\.)?lospec\.com\/palette-list\/([a-z0-9-]+)/i)?.[1]?.toLowerCase() ?? '';

/** Trae UNA paleta por la API pública de Lospec (la que el usuario pegó; no se recorre el catálogo). */
export async function traerLospec(slug) {
  let d;
  try {
    d = ES_ESCRITORIO ? await invocar('paleta_lospec', { slug }) : await (await fetch(`https://lospec.com/palette-list/${slug}.json`)).json();
  } catch {
    throw new Error(t('Lospec no respondió. Descarga la paleta desde su página (.hex) y arrástrala aquí, o pega los códigos.'));
  }
  const tonos = Array.isArray(d?.colors) ? aCuatro(d.colors.filter(valido)) : null;
  if (!tonos) throw new Error(t('Esa paleta no tiene al menos 4 colores.'));
  return { nombre: d.author ? `${d.name} (${d.author})` : d.name, tonos: [tonos, tonos, tonos], grupo: 'mias' };
}

const CLAVE = 'nsui-paletas';
export function leerMias() {
  try {
    const v = JSON.parse(localStorage.getItem(CLAVE) ?? '[]');
    return Array.isArray(v) ? v.filter((p) => p?.tonos?.length === 3) : [];
  } catch {
    return [];
  }
}
export function guardarMias(lista) {
  try {
    localStorage.setItem(CLAVE, JSON.stringify(lista));
  } catch {
    // sin almacenamiento: duran hasta cerrar
  }
}
