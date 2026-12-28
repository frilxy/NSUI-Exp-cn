// Idioma de la interfaz. El español es el texto original (la clave de los diccionarios).
// Sistema de idiomas y chino: frilxy (NSUI-Exp-cn). Inglés y japonés: NSUI-Exp.
import { UI } from './traducciones.js';
import { MOTOR, REGLAS } from './traducciones-motor.js';
import { TEXTOS as EN, REGLAS as REGLAS_EN } from './traducciones-en.js';
import { TEXTOS as JA, REGLAS as REGLAS_JA } from './traducciones-ja.js';

const DICCIONARIOS = {
  en: { textos: EN, reglas: REGLAS_EN },
  ja: { textos: JA, reglas: REGLAS_JA },
  zh: { textos: { ...UI, ...MOTOR }, reglas: REGLAS },
};
const CLAVE = 'nsui-idioma';

export const IDIOMAS = [
  { id: 'es', nombre: 'Español', html: 'es', fecha: 'es-MX' },
  { id: 'en', nombre: 'English', html: 'en', fecha: 'en-US' },
  { id: 'ja', nombre: '日本語', html: 'ja', fecha: 'ja-JP' },
  { id: 'zh', nombre: '简体中文', html: 'zh-CN', fecha: 'zh-CN' },
];
const IDIOMA_POR_DEFECTO = 'zh';
const datos = (id) => IDIOMAS.find((i) => i.id === id) ?? IDIOMAS.find((i) => i.id === IDIOMA_POR_DEFECTO) ?? IDIOMAS[0];

function leerIdioma() {
  try {
    return datos(localStorage.getItem(CLAVE)).id;
  } catch {
    return IDIOMA_POR_DEFECTO;
  }
}

export const idioma = $state({ actual: leerIdioma() });

function aplicarIdioma() {
  if (typeof document !== 'undefined') document.documentElement.lang = datos(idioma.actual).html;
}

export function cambiarIdioma(valor) {
  idioma.actual = datos(valor).id;
  try {
    localStorage.setItem(CLAVE, idioma.actual);
  } catch {
    // sin localStorage
  }
  aplicarIdioma();
}

aplicarIdioma();

/** Traduce un texto de la interfaz. `parametros` rellena los {marcadores}. */
export function t(texto, parametros) {
  if (!texto) return texto;
  let s = DICCIONARIOS[idioma.actual]?.textos[texto] ?? texto;
  if (parametros) {
    s = s.replace(/\{(\w+)\}/g, (marca, nombre) =>
      Object.prototype.hasOwnProperty.call(parametros, nombre) ? String(parametros[nombre]) : marca,
    );
  }
  return s;
}

/** Traduce un aviso o error que viene del motor (Rust), con valores ya rellenados. */
export function trMensaje(texto) {
  const dic = DICCIONARIOS[idioma.actual];
  if (!texto || !dic) return texto;
  const s = String(texto);
  if (dic.textos[s]) return dic.textos[s];
  for (const [regla, reemplazo] of dic.reglas) {
    const m = regla.exec(s);
    // Las partes capturadas también se traducen si se conocen (p. ej. el motivo de un error).
    if (m) return reemplazo.replace(/\$(\d)/g, (_, n) => dic.textos[m[n]] ?? m[n] ?? '');
  }
  // Mensajes del tipo «archivo.zip: explicación»: traduce la explicación si se conoce.
  const dos = s.indexOf(': ');
  if (dos > 0) {
    const resto = s.slice(dos + 2);
    const traducido = trMensaje(resto);
    if (traducido !== resto) return s.slice(0, dos + 2) + traducido;
  }
  return s;
}

/** Nombres del tipo «RetroArch - Avance rápido»: traduce las partes por separado. */
export function traducirFuncion(nombre) {
  return String(nombre ?? '')
    .split(' - ')
    .map((parte) => t(parte))
    .join(' - ');
}

/** Locale para fechas y horas. */
export function localeFecha() {
  return datos(idioma.actual).fecha;
}
