import { ES_ESCRITORIO, invocar } from './lib/escritorio.js';
import { mount } from 'svelte';
import '@fontsource/inter/400.css';
import '@fontsource/inter/700.css';
import './app.css';
import App from './App.svelte';

export default mount(App, { target: document.getElementById('app') });

// En escritorio, los enlaces externos se abren en el navegador del sistema.
if (ES_ESCRITORIO) {
  document.addEventListener('click', (e) => {
    const a = e.target.closest?.('a[target="_blank"]');
    if (!a?.href.startsWith('https://')) return;
    e.preventDefault();
    invocar('abrir_enlace', { url: a.href }).catch(() => {});
  });
}
