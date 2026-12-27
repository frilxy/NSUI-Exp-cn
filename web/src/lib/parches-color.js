// Buscar parches para un juego. romhacking.net pide a los programas no entrar a su buscador ni a
// sus descargas (robots.txt) y los verifica, así que el programa solo arma el enlace: lo abre y
// descarga la persona en su navegador. En escritorio se reconoce el parche al llegar a Descargas.
import incluida from '../../public/parches.json';
import { ES_ESCRITORIO, invocar } from './escritorio.js';

const plano = (s) => {
  let x = s.normalize('NFD').replace(/\([^)]*\)|\[[^\]]*\]/g, ' ').replace(/\.[a-z0-9]{2,3}$/i, '');
  // «Bugs Bunny Crazy Castle II, The» → «The Bugs…»
  x = x.replace(/^(.*?), The\b/, 'The $1');
  return x.toLowerCase().replace(/[^a-z0-9]/g, '');
};
function indizar(lista) {
  const m = new Map();
  for (const p of lista) {
    if (typeof p?.nombre !== 'string' || !/^https:\/\//.test(p.url ?? '') || !Array.isArray(p.juegos)) continue;
    for (const j of p.juegos) m.set(`${p.consola ?? 'gb'}/${plano(String(j))}`, { nombre: p.nombre, url: p.url });
  }
  return m;
}

// La lista viene con el programa y se actualiza desde el sitio (web/public/parches.json).
let indice = indizar(incluida.parches);
let pedida = null;
export function actualizarLista() {
  pedida ??= fetch(ES_ESCRITORIO ? 'https://nsui-exp-web.vercel.app/parches.json' : '/parches.json', { cache: 'no-cache' })
    .then((r) => (r.ok ? r.json() : null))
    .then((d) => {
      if (Array.isArray(d?.parches) && d.parches.length) indice = indizar(d.parches);
    })
    .catch(() => {}); // sin internet: se queda la incluida
  return pedida;
}

/** Parche recomendado para un juego, buscando por sus posibles nombres. */
export function parcheRecomendado(consola, ...nombres) {
  for (const n of nombres) {
    const p = n && indice.get(`${consola}/${plano(n)}`);
    if (p) return p;
  }
  return null;
}

const CONSOLAS = {
  gb: 'Game Boy', gbc: 'Game Boy Color', gba: 'GBA', nes: 'NES', fds: 'Famicom Disk System', snes: 'SNES', gen: 'Genesis',
  gg: 'Game Gear', pce: 'TurboGrafx-16', ps1: 'PlayStation',
};
const IDIOMA = { es: 'Spanish translation', en: 'English translation', ja: 'Japanese translation', zh: 'Chinese translation' };
export const TIPOS = [['color', 'A color'], ['idioma', 'Traducción al español'], ['mejora', 'Mejoras y correcciones'], ['todo', 'Todos'], ['rom', 'Para mi ROM exacta']];
export const sePuedeBuscar = (consola) => consola in CONSOLAS;

const limpio = (n) => n.replace(/\.[a-z0-9]{2,4}$/i, '').replace(/\([^)]*\)|\[[^\]]*\]/g, ' ').replace(/\s-\s/g, ' ').replace(/["«»]/g, '').replace(/\s+/g, ' ').trim();

/**
 * Enlaces de búsqueda: en Google (romhacking.net y romhack.ing) y en el buscador del propio sitio.
 * Se buscan las fichas, no los .zip: los archivos no están en Google (robots.txt de romhacking.net).
 * «rom» busca por el CRC32, que las fichas publican para decir qué ROM necesita el parche.
 */
export function enlacesBusqueda(consola, nombre, tipo, idioma, crc = '') {
  const juego = limpio(nombre);
  // El buscador del sitio compara el título tal cual: sin subtítulo encuentra más («… 2 DX»).
  const corto = limpio(nombre.split(/\s-\s|: /)[0]) || juego;
  const extra = { color: '(DX OR color OR colorization)', idioma: `"${IDIOMA[idioma] ?? IDIOMA.en}"`, mejora: '(improvement OR bugfix OR restoration)', todo: '' }[tipo];
  const que = tipo === 'rom' ? [`"${crc}"`] : [juego, `"${CONSOLAS[consola]}"`, extra];
  const q = ['(site:romhacking.net OR site:romhack.ing)', ...que, '-inurl:reviews'].filter(Boolean).join(' ');
  const pagina = tipo === 'idioma' ? { page: 'translations', transsearch: 'Go' } : { page: 'hacks', hacksearch: 'Go' };
  return {
    google: 'https://www.google.com/search?' + new URLSearchParams({ q }),
    sitio: 'https://www.romhacking.net/?' + new URLSearchParams({ page: pagina.page, title: corto, perpage: '50', ...pagina }),
  };
}

export function abrirEnlace(url) {
  if (ES_ESCRITORIO) return invocar('abrir_enlace', { url });
  window.open(url, '_blank', 'noopener');
  return Promise.resolve();
}

/** Escritorio: avisa de cada archivo de parche nuevo en Descargas. Devuelve la función para parar. */
export function vigilarDescargas(alLlegar, alTerminar, minutos = 20) {
  let vivo = true;
  let vistos = null;
  const limite = Date.now() + minutos * 60000;
  const clave = (a) => `${a.nombre}|${a.tam}`;
  async function vuelta() {
    if (!vivo) return;
    if (Date.now() > limite) {
      vivo = false;
      return alTerminar();
    }
    try {
      const lista = await invocar('parches_en_descargas');
      if (!vistos) vistos = new Set(lista.map(clave));
      for (const a of lista) {
        if (!vivo || vistos.has(clave(a))) continue;
        vistos.add(clave(a));
        await alLlegar(a.nombre, a.legible ? new Uint8Array(await invocar('leer_parche', { nombre: a.nombre })) : null);
      }
    } catch {
      // un archivo a medio escribir se vuelve a intentar en la siguiente vuelta
    }
    setTimeout(vuelta, 1500);
  }
  vuelta();
  return () => (vivo = false);
}
