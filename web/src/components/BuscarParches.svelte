<script>
  // Buscar un parche: abre la búsqueda en el navegador y, en escritorio, lo reconoce al descargarse.
  import { t, trMensaje, idioma } from '../lib/i18n.svelte.js';
  import { ES_ESCRITORIO } from '../lib/escritorio.js';
  import { abrirEnlace, actualizarLista, enlacesBusqueda, parcheRecomendado, TIPOS, vigilarDescargas } from '../lib/parches-color.js';

  // `revisar(nombre, datos)` → {lista, error}; `aplicar(nombre, datos)` lo agrega al proyecto.
  let { consola, nombres, crc = '', revisar, aplicar } = $props();

  let lista = $state(0);
  actualizarLista().then(() => lista++);
  const recomendado = $derived((lista, parcheRecomendado(consola, ...nombres)));
  const tipos = $derived(TIPOS.filter(([id]) => (id !== 'color' || consola === 'gb') && (id !== 'rom' || (crc && consola !== 'ps1'))));
  let tipo = $state('');
  const elegido = $derived(tipos.some(([id]) => id === tipo) ? tipo : tipos[0][0]);
  const enlaces = $derived(enlacesBusqueda(consola, nombres.find(Boolean) ?? '', elegido, idioma.actual, crc));

  let parar = $state(null);
  let hallado = $state(null); // {nombre, datos, error}
  let aviso = $state('');
  $effect(() => () => parar?.());

  function esperar() {
    if (!ES_ESCRITORIO || parar) return;
    parar = vigilarDescargas(
      (nombre, datos) => {
        if (!datos) {
          aviso = t('Llegó «{nombre}», pero solo puedo leer .zip. Descomprímelo y agrega el parche que trae adentro.', { nombre });
          return;
        }
        const r = revisar(nombre, datos);
        if (!r) return; // un .zip que no trae parches
        aviso = '';
        hallado = { nombre, datos, error: r.error };
      },
      () => (parar = null),
    );
  }
  function detener() {
    parar?.();
    parar = null;
  }
  async function abrir(url) {
    aviso = '';
    hallado = null;
    esperar();
    try {
      await abrirEnlace(url);
    } catch (e) {
      detener();
      aviso = trMensaje(e?.message ?? e);
    }
  }
  function usar() {
    const h = hallado;
    hallado = null;
    detener();
    aplicar(h.nombre, h.datos);
  }
</script>

<div class="buscar">
  {#if recomendado}
    <p>{t('Recomendado para este juego:')} <b>{recomendado.nombre}</b> <button onclick={() => abrir(recomendado.url)}>{t('Abrir su página')}</button></p>
  {/if}
  <div class="fila">
    <label>{t('Buscar parches')}
      <select value={elegido} onchange={(e) => (tipo = e.currentTarget.value)}>
        {#each tipos as [id, nombre]}<option value={id}>{t(nombre)}</option>{/each}
      </select></label>
    <button class="principal" onclick={() => abrir(enlaces.google)}>{t('Buscar en Google')}</button>
    {#if elegido !== 'rom'}<button onclick={() => abrir(enlaces.sitio)}>{t('Buscar en romhacking.net')}</button>{/if}
  </div>
  {#if parar && !hallado}
    <p class="espera" role="status"><i></i> {t('Descarga el parche en tu navegador: lo reconozco cuando llegue a tu carpeta Descargas.')} <button onclick={detener}>{t('Dejar de esperar')}</button></p>
  {:else if !ES_ESCRITORIO}
    <p class="muted">{t('Se abre en otra pestaña. Descarga el parche y arrástralo aquí.')}</p>
  {/if}
  {#if hallado}
    <div class="hallado" class:mal={hallado.error} role="status">
      {#if hallado.error}
        <span>{t('Llegó «{nombre}», pero no sirve para tu juego: {error}.', { nombre: hallado.nombre, error: trMensaje(hallado.error) })}</span>
        <button onclick={() => (hallado = null)}>{t('Entendido')}</button>
      {:else}
        <span>{t('Llegó «{nombre}». ¿Lo aplico a este juego?', { nombre: hallado.nombre })}</span>
        <button class="principal" onclick={usar}>{t('Aplicar')}</button>
        <button onclick={() => (hallado = null)}>{t('No')}</button>
      {/if}
    </div>
  {/if}
  {#if aviso}<p class="error">{aviso}</p>{/if}
</div>

<style>
  .buscar { display: flex; flex-direction: column; gap: 8px; padding: 10px; border: 1px solid var(--line); border-radius: 8px; background: var(--panel); font-size: 12.5px; }
  p { margin: 0; }
  .fila { display: flex; flex-wrap: wrap; gap: 8px; align-items: center; }
  .fila label { display: flex; gap: 8px; align-items: center; font-weight: 600; }
  select { font: inherit; font-weight: 400; color: var(--ink); background: var(--bg); border: 1px solid var(--line); border-radius: 5px; padding: 4px 7px; }
  .principal { background: var(--accent); border-color: var(--accent); color: white; }
  .muted { color: var(--muted); }
  .espera { color: var(--suave); }
  .espera i { display: inline-block; width: 8px; height: 8px; margin-right: 4px; border-radius: 50%; background: var(--accent); animation: latido 1.4s infinite; }
  @keyframes latido { 50% { opacity: 0.25; } }
  @media (prefers-reduced-motion: reduce) { .espera i { animation: none; } }
  .hallado { display: flex; flex-wrap: wrap; gap: 8px; align-items: center; padding: 8px 10px; border: 1px solid #3f7d4d; border-radius: 6px; background: #16241a; }
  .hallado.mal { border-color: var(--bad); background: #2a1618; }
</style>
