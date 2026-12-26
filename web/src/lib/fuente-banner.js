// Fuentes CJK para el pie del banner (Source Han Sans SC y JP, licencia OFL).
// El motor usa Liberation Sans Bold por defecto, que no tiene glifos chinos ni japoneses.
// Cuando el texto del pie contiene caracteres CJK se le pasa una de estas fuentes al motor.

import { idioma, t } from './i18n.svelte.js';
import fuenteUrl from '../../../assets/fonts/SourceHanSansSC-Bold.otf?url';
import fuenteJaUrl from '../../../assets/fonts/SourceHanSansJP-Bold.otf?url';
import licenciaUrl from '../../../assets/fonts/LICENSE-SourceHanSans.txt?url';

const URLS = { sc: fuenteUrl, jp: fuenteJaUrl };
export const licenciaFuenteCjk = licenciaUrl;

// Caracteres CJK (han, kana, hangul) y puntuación / formas de ancho completo.
const CJK = /[\u2E80-\u2FFF\u3000-\u303F\u3040-\u30FF\u3400-\u4DBF\u4E00-\u9FFF\uF900-\uFAFF\uFF00-\uFFEF\uAC00-\uD7AF]/;

const promesas = {};
let cola = Promise.resolve();
let motorActual = null;
let fuenteActual = null; // null = fuente incluida en el motor, 'sc' o 'jp' = Source Han Sans

/** 'jp' si trae kana (o la interfaz está en japonés), 'sc' para el resto de CJK, null si no hace falta. */
export function fuenteNecesaria(texto) {
  const s = texto || '';
  if (!CJK.test(s)) return null;
  if (/[\u3040-\u30FF]/.test(s)) return 'jp';
  return idioma.actual === 'ja' && !/[\uAC00-\uD7AF]/.test(s) ? 'jp' : 'sc';
}

/** Texto efectivo del pie, igual que en el motor (si footer1 está vacío usa short_name). */
export function textoPie(o) {
  const linea1 = (o?.footer1 ?? '').trim() ? o.footer1 : (o?.short_name ?? '');
  return `${linea1}\n${o?.footer2 ?? ''}`;
}

function cargarFuente(cual) {
  if (!promesas[cual]) {
    promesas[cual] = fetch(URLS[cual])
      .then((r) => {
        if (!r.ok) throw new Error(t('no se pudo cargar la fuente ({estado})', { estado: r.status }));
        return r.arrayBuffer();
      })
      .then((b) => new Uint8Array(b));
    promesas[cual].catch(() => {
      delete promesas[cual];
    });
  }
  return promesas[cual];
}

/**
 * Aplica al motor la fuente que necesita el texto del pie.
 * Las llamadas se encadenan para que una carga lenta no pise un cambio posterior.
 * Devuelve true si hubo que cambiar la fuente del motor.
 */
export function usarFuenteBanner(motor, texto) {
  const tarea = cola.then(async () => {
    if (!motor) return false;
    const deseado = fuenteNecesaria(texto);
    if (motor === motorActual && deseado === fuenteActual) return false;
    if (deseado) motor.set_footer_font(await cargarFuente(deseado));
    else motor.set_footer_font(new Uint8Array());
    motorActual = motor;
    fuenteActual = deseado;
    return true;
  });
  cola = tarea.catch(() => {});
  return tarea;
}

/** Variante que recibe las opciones del proyecto. */
export function aplicarFuenteBanner(motor, o) {
  return usarFuenteBanner(motor, textoPie(o));
}
