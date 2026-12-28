<div align="center">

<img src="desktop/src-tauri/icons/128x128@2x.png" width="112" alt="Ícono de NSUI-Exp">

# NSUI-Exp

**Convierte tus juegos retro en títulos instalables (CIA) para Nintendo 3DS.**

Continuación de *New Super Ultimate Injector for 3DS* (beta 27) de **Asdolo**, reescrita desde cero en Rust.

[**Abrir en el navegador**](https://nsui-exp-web.vercel.app) · [**Descargar para Windows, Linux y Mac**](https://github.com/muguiwara23/NSUI-Exp/releases/tag/escritorio)

**Español** · [English](README.en.md)

<img src="docs/img/biblioteca.webp" alt="Biblioteca de proyectos con una tarjeta por consola">

</div>

> [!IMPORTANT]
> **Usa solo ROMs tuyas, sacadas de tu propio juego original. No apoyamos la piratería.**
> NSUI-Exp no incluye juegos, no los descarga ni dice dónde conseguirlos. No pidas ni compartas ROMs en este repositorio.

## Qué hace

- **12 plataformas y 54 métodos**: Virtual Console, RetroArch y emuladores hechos para la 3DS.
- **Ícono y banner 3D automáticos**, con la portada y la pantalla de título de cada juego.
- **Fondos automáticos** alrededor del juego, hechos con su propia portada.
- **Paletas de color** para Game Boy, con vista previa sobre una captura real del juego.
- **Filtro Oscuro** para cansar menos la vista.
- **Parches**: los busca, los aplica y, si ponen un juego de Game Boy a color, cambia el proyecto solo.
- **Biblioteca de proyectos**: guarda tu trabajo y genera varios CIAs de una vez.
- **Instalación por Wi-Fi** con FBI, desde la versión de escritorio.
- **Todo en tu equipo**: las ROMs, los proyectos y los CIAs no se suben a ningún servidor.

## Cómo se usa

1. Arrastra la ROM de tu juego original a la biblioteca. El programa reconoce la consola y busca la portada.
2. Revisa el nombre, el ícono y el banner, y elige el método.
3. Pulsa **Generar CIA**.
4. Instálalo en tu 3DS con FBI: por la tarjeta SD, o con **Instalar en 3DS** en la versión de escritorio.

<img src="docs/img/editor.webp" alt="Editor de un juego de Game Boy Advance con la vista previa del ícono y del banner 3D">

## Fondos automáticos

El espacio que sobra alrededor del juego se llena con un fondo hecho a partir de su portada o de su pantalla de título.
Hay cuatro estilos, y también puedes subir tu propia imagen de 400×240.

| Pixel | Portada desenfocada |
| :---: | :---: |
| <img src="docs/img/fondo-pixel.webp" alt="Fondo de estilo pixel"> | <img src="docs/img/fondo-desenfoque.webp" alt="Fondo con la portada desenfocada"> |
| **Patrón con los colores del juego** | **Portada a los lados** |
| <img src="docs/img/fondo-patron.webp" alt="Fondo con un patrón"> | <img src="docs/img/fondo-lados.webp" alt="Fondo con la portada a los lados"> |

El editor muestra cómo quedarán la pantalla de arriba y la de abajo antes de crear el CIA. En la Virtual Console de Game Boy y
Game Boy Color, el marco o el fondo sale al abrir el juego con SELECT o START presionado; al abrirlo normal, los lados quedan en
negro.

<img src="docs/img/fondo.webp" alt="Vista previa del fondo pixel en el editor">

## Paletas de color para Game Boy

Los juegos en blanco y negro se pueden colorear. Cada paleta se ve sobre una captura del juego, y el programa avisa si es
muy brillante o si sus tonos se confunden.

<img src="docs/img/paletas.webp" alt="Paletas sugeridas para un juego, pintadas sobre una captura">

- Paletas sacadas de la portada, las que Nintendo asignó en Game Boy Color y Super Game Boy, y las de las pantallas originales.
- Una sección de **paletas suaves para la vista**, dos de ellas invertidas para jugar de noche.
- Las tuyas: pega un enlace de Lospec, escribe los colores o carga un archivo `.hex`, `.gpl` o `.pal`.
- **Filtro Oscuro** con tres niveles, que se puede combinar con cualquier paleta.

<img src="docs/img/paletas-suaves.webp" alt="Paletas suaves con el Filtro Oscuro en nivel medio">

## Parches

Traducciones, versiones a color y mejoras hechas por fans, sin usar otro programa.

<img src="docs/img/parches.webp" alt="Buscador de parches con el aviso de que llegó uno a Descargas">

- **Busca** en Google parches de romhacking.net y romhack.ing, por el nombre del juego o por la huella (CRC32) de tu ROM.
- **Recomienda** un parche a color para 32 juegos de Game Boy.
- **Lo reconoce al descargarlo** (escritorio): cuando llega a tu carpeta Descargas, pregunta si lo aplica.
- **Formatos:** IPS, BPS, UPS, APS y xdelta, también dentro de un `.zip`.
- Tu ROM original no se modifica: el parche se aplica a la copia que va dentro del CIA.

## Consolas y métodos

| Consola | Métodos |
| --- | --- |
| Game Boy y Game Boy Color | Virtual Console (normal, cable link y alternativa), Gambatte, TGB Dual |
| Game Boy Advance | Virtual Console, mGBA 0.11 sin RetroArch, mGBA, gpSP |
| NES / Famicom | Virtual Console (normal y alternativa), VirtuaNES, FCEUmm, QuickNES, Nestopia |
| Famicom Disk System | Virtual Console, VirtuaNES, FCEUmm, Nestopia |
| SNES / Super Famicom | Virtual Console (solo New 3DS), Snes9x para Old 3DS, PocketSNES, CATSFC, CATSFC Plus |
| Mega Drive / Genesis | PicoDrive, Genesis Plus GX |
| Game Gear | Virtual Console |
| PC Engine / TurboGrafx-16 | Virtual Console (solo HuCard, no CD) |
| PlayStation | PSX3D (BreadBox), con CHD, PBP o ISO de un solo archivo |
| Arcade | CPS1, CPS2 y Neo Geo con FB Alpha; Neo Geo con neo3ds, recomendado en Old 3DS |
| Sitio web | Acceso directo que abre una página en el navegador de la 3DS |

La mayoría de los núcleos de RetroArch vienen en dos versiones: la original de NSUI y RetroArch 1.22, más nueva y todavía
en prueba. El programa indica cuáles convienen en Old 3DS y cuáles en New 3DS.

| Neo Geo | PlayStation |
| :---: | :---: |
| <img src="docs/img/arcade.webp" alt="Metal Slug 3 en el editor"> | <img src="docs/img/ps1.webp" alt="Un juego de PlayStation en el editor"> |

## Idiomas

Español, inglés, japonés y chino simplificado. Se cambian desde la barra superior.

| English | 日本語 | 简体中文 |
| :---: | :---: | :---: |
| <img src="docs/img/idioma-en.webp" alt="Interfaz en inglés"> | <img src="docs/img/idioma-ja.webp" alt="Interfaz en japonés"> | <img src="docs/img/idioma-zh.webp" alt="Interfaz en chino"> |

La traducción al chino, el sistema de idiomas y el menú de la Virtual Console en chino son de
[frilxy](https://github.com/frilxy/NSUI-Exp-cn).

## Instalar la versión de escritorio

1. Descarga el `.zip` de tu sistema desde [Releases](https://github.com/muguiwara23/NSUI-Exp/releases/tag/escritorio).
2. Descomprime **todo** el archivo.
3. Abre NSUI-Exp. En Windows y Linux, la carpeta `recursos` debe quedar junto al programa; en Mac ya va dentro.

## Estado

**En prueba:** los métodos con RetroArch 1.22, mGBA 0.11, Game Gear, PC Engine, Arcade, los fondos automáticos, las paletas,
el Filtro Oscuro y los parches a color. **Pendiente:** Video, y PlayStation con varios archivos.

Si algo falla, abre un [issue](https://github.com/muguiwara23/NSUI-Exp/issues) con la consola, el método, tu modelo de 3DS y
una foto de la pantalla.

## Créditos

- **Asdolo**: New Super Ultimate Injector, los inyectores de Game Gear y PC Engine, Ultimate Web Forwarder y
  [gba-sleephack](https://github.com/asdolo/gba-sleephack). Las bases, plantillas y bases de datos salen de su trabajo.
- **frilxy**: traducción al chino y sistema de idiomas.
- **endrift** y colaboradores: [mGBA](https://github.com/mgba-emu/mgba) (MPL 2.0).
- **zzcx88** y colaboradores: [neo3ds](https://github.com/zzcx88/neo3ds) (**GPL-2.0, solo uso no comercial**).
- **BreadChaser**: PSX3D y BreadBox.
- **Marc Robledo**: RomPatcher.js, referencia de los formatos de parche.
- **libretro**: RetroArch, sus núcleos, las portadas y las capturas.
- **devkitPro**, **3DSGuy / profi200**, **dnasdw** y **Steveice10**: herramientas y formatos de la 3DS.

La lista completa está en el programa, en **Ayuda → Acerca de NSUI-Exp**.

Proyecto de fans, sin relación con Nintendo ni con los dueños de los juegos. Los nombres y las imágenes de los juegos pertenecen a sus dueños y aparecen solo como ejemplo.

---

## Información técnica

<details>
<summary><b>Estructura del repositorio</b></summary>

| Carpeta | Contenido | Fase |
| --- | --- | --- |
| `reference/csharp/` | NSUI beta 27 descompilado + arreglos "exp" (C#, .NET 4.8). Es el **oráculo**. | R0 |
| `oracle/` | Casos de prueba y hashes esperados generados con la referencia | R0 |
| `crates/nsui-formats` | Formatos de 3DS: CIA, NCCH, ExeFS, RomFS, SMDH, LZ11, texturas, banner | R1 |
| `crates/nsui-core` | Motor: bases, VC de todas las consolas, RetroArch, VirtuaNES, Snes9x, ícono, banners | R1–R5 |
| `crates/nsui-neo3ds` | Convertidor de Neo Geo para el motor neo3ds (port de [zzcx88/neo3ds](https://github.com/zzcx88/neo3ds), **GPL-2.0, solo uso no comercial**) | R5 |
| `crates/nsui-cli` | `nsui-exp`, línea de comandos | R2 |
| `crates/nsui-wasm` | Puente WebAssembly para la web | R3 |
| `web/` | Interfaz Svelte 5 + Vite+, motor en WebAssembly | R3 |
| `desktop/` | App Tauri 2 con la misma interfaz | R4 |
| `tools/` | Utilidades: extractor de recursos del .exe, descompilador | R0 |
| `scripts/` | Scripts de compilación | R0 |

Documento de diseño: [`docs/DESIGN.md`](docs/DESIGN.md).

</details>

<details>
<summary><b>Reglas del repositorio</b></summary>

- **Nunca** se suben ROMs, BIOS de consolas, CIAs de juegos ni ejecutables (ver `.gitignore`).
- Las bases de CIA, bases de datos y plantillas de NSUI beta 27 están en `recursos/`, con `manifest.json`.
- Ningún dato personal (rutas, nombre de equipo, usuario) entra en binarios ni en CIAs.

</details>

<details>
<summary><b>Cómo se comprobó el motor</b></summary>

- GBA (Virtual Console, mGBA, gpSP): los 7 casos del oráculo salen **idénticos** a NSUI beta 27
  (`cargo run --release -p nsui-core --example oracle_gba`). Probado en Old 3DS.
- `cargo run --release -p nsui-core --example todas` arma un CIA con cada método.
- Suspensión y reinicio de GBA: port de gba-sleephack, idéntico byte por byte a la herramienta de Asdolo (15/15 casos).
- Descarga Simple (Download Play) de la VC de NES/FDS y vista previa 3D del banner como NSUI.
- Game Gear y PC Engine: bases de los inyectores de Asdolo de 2016, convertidas a CIA sin ExInjector.
- La base `base_cia_arcade_neo3ds` lleva el `engine.elf` oficial sin cambios; `db_neo3ds` es su lista de romsets.

</details>

<details>
<summary><b>Recursos y línea de comandos</b></summary>

- **Web:** el sitio descarga solo los recursos de la consola que se usa y los guarda en el navegador.
- **Línea de comandos:** `--recursos recursos` (o cualquier carpeta con esos archivos).

```text
nsui-exp crear --rom JUEGO --recursos recursos [--metodo ID] [--icono img] [--banner img] ...
nsui-exp info ARCHIVO.cia
nsui-exp vista ARCHIVO.cia CARPETA
```

El `.exe` de Windows lo compila GitHub Actions (`.github/workflows/windows-cli.yml`).

</details>

<details>
<summary><b>Fondos, color y parches por dentro</b></summary>

`crates/nsui-core/src/fondo.rs` arma una imagen de 400×240 con la portada o la pantalla de título
(estilos: pixel, desenfocada, patrón y portada a los lados). La usan la VC de GB/GBC, VirtuaNES, Snes9x,
los forwarders de RetroArch 1.22 (overlay) y mGBA sin RetroArch (`forwarders/parche_mgba.py`).

mGBA se compila desde su repositorio oficial con `.github/workflows/mgba.yml` (en una rama aparte).

- `web/src/lib/paletas.js` y `Paletas.svelte`: paletas para juegos de Game Boy en blanco y negro, con vista previa
  sobre una captura (libretro-thumbnails). Las de Nintendo salen de las tablas de Gambatte. Las de Lospec se
  cargan de una en una por su API, con el enlace que pegue el usuario: sus términos no permiten copiar el catálogo.
- `crates/nsui-core/src/parches.rs`: IPS, BPS, UPS, APS de GBA y xdelta, también dentro de un .zip. Se aplican a la
  ROM antes de armar el CIA. Comparado contra RomPatcher.js y xdelta3 (menos APS).
- `web/src/lib/parches-color.js` y `BuscarParches.svelte`: buscador de parches. Abre en el navegador una búsqueda de
  Google limitada a romhacking.net y romhack.ing (por nombre, o por el CRC32 de la ROM) o el buscador del sitio.
  No descarga nada de esos sitios. En escritorio, `desktop/src-tauri/src/parches.rs` avisa cuando llega un parche a
  Descargas y ofrece aplicarlo.
- `web/public/parches.json`: lista de parches recomendados. Se edita ahí y la app de escritorio la lee de la web, sin
  tener que sacar otra versión.

</details>

<details>
<summary><b>Traducciones</b></summary>

Las claves de los diccionarios (`web/src/lib/traducciones*.js`) son los textos en español: lo que falte se muestra en español.

</details>

<details>
<summary><b>Compilar la referencia C#</b></summary>

```bash
scripts/build-reference.sh "/ruta/New Super Ultimate Injector for 3DS.exe"   # el .exe original beta 27
```

Requiere dotnet SDK 8 y mono-devel (ensamblados de referencia .NET 4.8). La compilación es reproducible.

</details>
