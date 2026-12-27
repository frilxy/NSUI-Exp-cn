<script>
  // Galería de paletas para juegos de Game Boy en blanco y negro. Cada tarjeta es la captura del
  // juego ya pintada con esa paleta (y con el Filtro Oscuro), para verla antes de elegirla.
  import { t } from '../lib/i18n.svelte.js';
  import { COLECCION, GRISES, GRUPOS, colorear, guardarMias, leerCodigos, leerMias, paletasDelJuego, revisar, slugLospec, traerLospec } from '../lib/paletas.js';

  let { o = $bindable(), mo, motor, rom, captura, imagenes = 0 } = $props();

  const esVC = $derived(mo.kind === 'VirtualConsole');
  let mias = $state(leerMias());
  let grupo = $state('juego');
  let segunda = $state(false);
  let nuevo = $state('');
  let mensaje = $state('');
  let ocupado = $state(false);

  const original = $derived({ nombre: 'Original', grupo: 'juego', original: true, tonos: esVC ? [0, 1, 2].map(() => mo.palettes.default.slice(1)) : GRISES });
  const delJuego = $derived((imagenes, motor ? [original, ...paletasDelJuego(rom, JSON.parse(motor.cover_palettes()))] : [original]));
  const lista = $derived(grupo === 'juego' ? delJuego : grupo === 'mias' ? mias : COLECCION.filter((p) => p.grupo === grupo));

  const clave = (tonos) => JSON.stringify(tonos).toLowerCase();
  const pareja = (tonos) => clave(tonos[0]) === clave(tonos[1]) && clave(tonos[0]) === clave(tonos[2]);
  const actual = $derived.by(() => {
    if (esVC) {
      if (o.colorization === 'old') {
        const p = (segunda ? o.palette_alternative : o.palette_default).slice(1);
        return clave([p, p, p]);
      }
    } else if (o.core_options.gambatte_gb_colorization !== 'custom') {
      return o.core_options.gambatte_gb_colorization === 'disabled' ? clave(GRISES) : '';
    }
    return clave([o.palette_bg, o.palette_obj0, o.palette_obj1]);
  });

  function usar(p) {
    const [bg, o0, o1] = p.tonos.map((x) => [...x]);
    if (esVC) {
      if (p.original) {
        Object.assign(o, { colorization: 'old', palette_default: [...mo.palettes.default], palette_alternative: [...mo.palettes.alternative] });
      } else if (pareja(p.tonos)) {
        o.colorization = 'old';
        o[segunda ? 'palette_alternative' : 'palette_default'] = [bg[0], ...bg];
      } else {
        Object.assign(o, { colorization: 'bootstrap1', palette_bg: bg, palette_obj0: o0, palette_obj1: o1 });
      }
    } else {
      o.core_options.gambatte_gb_colorization = p.original ? 'disabled' : 'custom';
      if (!p.original) Object.assign(o, { palette_bg: bg, palette_obj0: o0, palette_obj1: o1 });
    }
  }

  function agregar(p) {
    mias = [p, ...mias.filter((x) => clave(x.tonos) !== clave(p.tonos))].slice(0, 200);
    guardarMias($state.snapshot(mias));
    grupo = 'mias';
    usar(p);
    nuevo = '';
  }
  function quitar(p) {
    mias = mias.filter((x) => x !== p);
    guardarMias($state.snapshot(mias));
  }

  async function leer(texto, nombre) {
    mensaje = '';
    const slug = slugLospec(texto);
    ocupado = true;
    try {
      if (slug) return agregar(await traerLospec(slug));
      const c = leerCodigos(texto);
      if (!c) throw new Error(t('No encontré 4 colores. Pega códigos como #e0d3b4 separados por espacios o comas.'));
      agregar({ nombre: nombre || c.join(' '), tonos: [c, c, c], grupo: 'mias' });
    } catch (e) {
      mensaje = e.message;
    } finally {
      ocupado = false;
    }
  }
  async function leerArchivo(file) {
    if (file) await leer(await file.text(), file.name.replace(/\.[^.]+$/, ''));
  }

  // Cada tarjeta se pinta al aparecer y cuando cambian la captura o el filtro.
  function mini(canvas, datos) {
    const pintar = ({ tonos, img, nivel }) => {
      const g = canvas.getContext('2d');
      if (img) {
        canvas.width = img.w; canvas.height = img.h;
        g.putImageData(colorear(img, tonos[0], nivel), 0, 0);
      } else {
        canvas.width = 160; canvas.height = 144;
        tonos[0].forEach((c, i) => { g.fillStyle = c; g.fillRect(i * 40, 0, 40, 144); });
      }
    };
    pintar(datos);
    return { update: pintar };
  }
</script>

<h4>{t('Color del juego (blanco y negro)')}</h4>
<div class="grupos" role="tablist" aria-label={t('Grupos de paletas')}>
  {#each GRUPOS as [id, nombre]}
    <button role="tab" aria-selected={grupo === id} class:activo={grupo === id} onclick={() => (grupo = id)}>{t(nombre)}{id === 'mias' && mias.length ? ` (${mias.length})` : ''}</button>
  {/each}
</div>

{#if esVC && o.colorization === 'old'}
  <label class="check"><input type="checkbox" bind:checked={segunda} /> {t('Elegir la segunda paleta (en la consola se cambia con L+R)')}</label>
{/if}

<div class="galeria">
  {#each lista as p (p.grupo + p.nombre + clave(p.tonos))}
    {@const aviso = revisar(p.tonos[0], o.filtro_oscuro)}
    <div class="celda">
      <button class="paleta" class:elegida={actual === clave(p.tonos)} aria-pressed={actual === clave(p.tonos)} onclick={() => usar(p)}>
        <canvas use:mini={{ tonos: p.tonos, img: captura, nivel: o.filtro_oscuro }}></canvas>
        <span class="muestras">
          {#each pareja(p.tonos) ? [p.tonos[0]] : p.tonos as fila}<span>{#each fila as c}<i style:background={c}></i>{/each}</span>{/each}
        </span>
        <span class="nombre">{p.grupo === 'sgb' ? `SGB ${p.nombre}` : p.grupo === 'mias' ? p.nombre : t(p.nombre)}</span>
        {#if aviso}<small class:ojo={aviso === 'brillante'}>{aviso === 'brillante' ? t('Muy brillante') : t('Tonos muy parecidos')}</small>{/if}
      </button>
      {#if p.grupo === 'mias'}<button class="quitar" title={t('Quitar')} aria-label={t('Quitar')} onclick={() => quitar(p)}>×</button>{/if}
    </div>
  {:else}
    <p class="muted">{t('Aún no tienes paletas propias. Agrega una abajo.')}</p>
  {/each}
</div>
<p class="muted">
  {t('La captura muestra los colores del escenario. Con tres filas de color, los personajes usan la segunda y la tercera.')}
</p>

<div class="agregar" role="group" ondragover={(e) => e.preventDefault()} ondrop={(e) => { e.preventDefault(); leerArchivo(e.dataTransfer.files?.[0]); }}>
  <input bind:value={nuevo} placeholder={t('Enlace de Lospec o códigos: #e0d3b4 #b39e7a #6b5a45 #2b241e')} aria-label={t('Enlace o códigos de la paleta')}
    onkeydown={(e) => e.key === 'Enter' && nuevo.trim() && leer(nuevo)} />
  <button disabled={!nuevo.trim() || ocupado} onclick={() => leer(nuevo)}>{ocupado ? t('Buscando…') : t('Agregar paleta')}</button>
  <label class="archivo">{t('Archivo .hex, .gpl o .pal…')}<input type="file" accept=".hex,.gpl,.pal,.txt" hidden
    onchange={(e) => { const f = e.currentTarget.files?.[0]; e.currentTarget.value = ''; leerArchivo(f); }} /></label>
</div>
{#if mensaje}<p class="error">{mensaje}</p>{/if}

<style>
  h4 { margin: 14px 0 6px; font-size: 12.5px; color: var(--suave); }
  .grupos { display: flex; flex-wrap: wrap; gap: 6px; margin-bottom: 8px; }
  .grupos button { padding: 4px 10px; font-size: 12px; border-radius: 12px; border: 1px solid var(--line); background: none; color: var(--muted); cursor: pointer; }
  .grupos .activo { background: var(--panel); color: var(--ink); border-color: var(--line2); font-weight: 600; }
  .check { display: flex; gap: 6px; align-items: center; font-size: 12px; margin-bottom: 8px; }
  .galeria { display: grid; grid-template-columns: repeat(auto-fill, minmax(128px, 1fr)); gap: 10px; max-height: 420px; overflow: auto; padding: 2px; }
  .celda { position: relative; }
  .paleta { width: 100%; height: 100%; display: flex; flex-direction: column; gap: 4px; padding: 6px; text-align: left; font: inherit; font-size: 11.5px; line-height: 1.3; cursor: pointer;
            color: var(--ink); background: var(--panel); border: 2px solid var(--line); border-radius: 8px; }
  .paleta:hover { border-color: var(--line2); }
  .paleta.elegida { border-color: var(--accent); }
  .paleta canvas { width: 100%; height: auto; image-rendering: pixelated; border-radius: 4px; display: block; }
  .muestras { display: flex; flex-direction: column; gap: 1px; }
  .muestras span { display: flex; height: 6px; }
  .muestras i { flex: 1; }
  .nombre { overflow-wrap: anywhere; }
  .paleta small { color: var(--muted); font-size: 10.5px; }
  .paleta small.ojo { color: #e0b25a; }
  .quitar { position: absolute; top: 9px; right: 9px; width: 20px; height: 20px; padding: 0; line-height: 1; border: none; border-radius: 10px; background: #000a; color: white; cursor: pointer; }
  .muted { margin: 8px 0; font-size: 12px; color: var(--muted); }
  .agregar { display: flex; flex-wrap: wrap; gap: 8px; align-items: center; }
  .agregar input:not([type]) { flex: 1 1 260px; font: inherit; font-size: 12.5px; padding: 5px 8px; color: var(--ink); background: var(--bg); border: 1px solid var(--line); border-radius: 5px; }
  .archivo { padding: 4px 10px; border: 1px solid var(--line); border-radius: 5px; cursor: pointer; font-size: 12px; background: var(--boton); }
</style>
