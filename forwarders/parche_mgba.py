#!/usr/bin/env python3
"""Convierte el mGBA oficial para 3DS (0.11) en la base de «mGBA directo» de NSUI-Exp.
mGBA 0.11 ya abre el juego que indique `romfs:/filename`; esto agrega:
- carpeta propia por juego (`sdmc:/nsui_forwarders_data/<juego>/`), para no tocar la
  configuración ni las partidas de un mGBA normal instalado en la consola;
- valores iniciales de pantalla, filtro y guardado automático (`romfs:/nsui.txt`), y brillo del Filtro Oscuro;
- fondo alrededor del juego (`romfs:/nsui_fondo.bin`, textura RGB565 de 512x256);
- BIOS de GBA opcional (`romfs:/gba_bios.bin`).
Uso: parche_mgba.py <carpeta de mGBA>"""
import pathlib, sys

raiz = pathlib.Path(sys.argv[1])


def cambiar(archivo, pares):
    p = raiz / archivo
    s = p.read_text()
    for viejo, nuevo in pares:
        assert s.count(viejo) == 1, f"{archivo}: se esperaba 1 vez y hay {s.count(viejo)}: {viejo[:70]!r}"
        s = s.replace(viejo, nuevo)
    p.write_text(s)


cambiar("src/core/config.c", [
    ("""#elif defined(__3DS__)
	snprintf(out, outLength, "/%s", projectName);
	FSUSER_CreateDirectory(sdmcArchive, fsMakePath(PATH_ASCII, out), 0);
""", """#elif defined(__3DS__)
	snprintf(out, outLength, "/nsui_forwarders_data");
	FSUSER_CreateDirectory(sdmcArchive, fsMakePath(PATH_ASCII, out), 0);
	snprintf(out, outLength, "/nsui_forwarders_data/%s", nsuiCarpeta[0] ? nsuiCarpeta : "mgba");
	FSUSER_CreateDirectory(sdmcArchive, fsMakePath(PATH_ASCII, out), 0);
"""),
    ("void mCoreConfigDirectory(char* out, size_t outLength) {",
     "#ifdef __3DS__\nchar nsuiCarpeta[192]; // NSUI-Exp: carpeta del juego\n#endif\n\nvoid mCoreConfigDirectory(char* out, size_t outLength) {"),
])

cambiar("src/feature/gui/gui-runner.c", [
    ("""	char basedir[64];
	mCoreConfigDirectory(basedir, sizeof(basedir));
	strlcat(basedir, "/forwarders", sizeof(basedir));
""", """	char basedir[PATH_MAX];
	mCoreConfigDirectory(basedir, sizeof(basedir));
	strlcat(basedir, "/mgba", sizeof(basedir));
"""),
])

cambiar("src/platform/3ds/main.c", [
    ("		color = 0xFFFFFFFF;\n		switch (darkenMode) {", "		color = 0xFF000000 | nsuiBrillo * 0x010101;\n		switch (darkenMode) {"),
    ("static bool core2;\n", "static bool core2;\n\n// NSUI-Exp: fondo alrededor del juego.\nstatic C3D_Tex nsuiFondo;\nstatic bool nsuiFondoListo = false;\n"),
    ("static u32 _setupTex(int out, bool faded) {", r"""// NSUI-Exp: valores iniciales del forwarder.
extern char nsuiCarpeta[192];
static unsigned nsuiPantalla = SM_PA_TOP;
static unsigned nsuiFiltro = FM_LINEAR_3x;
static int nsuiGuardar = 1;
static unsigned nsuiBrillo = 255; // Filtro Oscuro: 255 = sin cambio

static void _nsuiLeer(void) {
	FILE* f = fopen("romfs:/nsui.txt", "r");
	if (!f) {
		return;
	}
	if (fgets(nsuiCarpeta, sizeof(nsuiCarpeta), f)) {
		nsuiCarpeta[strcspn(nsuiCarpeta, "\r\n")] = '\0';
	}
	unsigned pantalla, filtro, brillo = 255;
	int guardar;
	if (fscanf(f, "%u %u %d %u", &pantalla, &filtro, &guardar, &brillo) >= 3) {
		nsuiBrillo = brillo < 64 ? 64 : (brillo > 255 ? 255 : brillo);
		nsuiPantalla = pantalla;
		nsuiFiltro = filtro;
		nsuiGuardar = guardar;
	}
	fclose(f);
}

static void _nsuiIniciar(struct mGUIRunner* runner) {
	mCoreConfigSetDefaultUIntValue(&runner->config, "screenMode", nsuiPantalla);
	mCoreConfigSetDefaultUIntValue(&runner->config, "filterMode", nsuiFiltro);
	mCoreConfigSetDefaultIntValue(&runner->config, "autosave", nsuiGuardar);
	mCoreConfigSetDefaultIntValue(&runner->config, "autoload", nsuiGuardar);
	FILE* f = fopen("romfs:/gba_bios.bin", "rb");
	if (f) {
		fclose(f);
		mCoreConfigSetDefaultIntValue(&runner->config, "useBios", 1);
		mCoreConfigSetDefaultValue(&runner->config, "gba.bios", "romfs:/gba_bios.bin");
	}
	f = fopen("romfs:/nsui_fondo.bin", "rb");
	if (f) {
		// Ya viene en el orden de la GPU: se lee directo a la textura (256 KB).
		if (C3D_TexInit(&nsuiFondo, 512, 256, GPU_RGB565)) {
			if (fread(nsuiFondo.data, 1, 512 * 256 * 2, f) == 512 * 256 * 2) {
				C3D_TexFlush(&nsuiFondo);
				C3D_TexSetWrap(&nsuiFondo, GPU_CLAMP_TO_EDGE, GPU_CLAMP_TO_EDGE);
				C3D_TexSetFilter(&nsuiFondo, GPU_NEAREST, GPU_NEAREST);
				nsuiFondoListo = true;
			} else {
				C3D_TexDelete(&nsuiFondo);
			}
		}
		fclose(f);
	}
}

static void _nsuiDibujarFondo(int ancho, bool faded) {
	if (!nsuiFondoListo || screenMode < SM_PA_TOP || screenMode == SM_SF_TOP) {
		return;
	}
	ctrActivateTexture(&nsuiFondo);
	ctrAddRectEx(faded ? 0xFF484848 : 0xFFFFFFFF, 0, 0, ancho, 240, 0, 0, 400, 240, 0);
	ctrFlushBatch();
}

static u32 _setupTex(int out, bool faded) {"""),
    ("	uint32_t color = _setupTex(activeOutputTexture, faded);",
     "	if (screenMode == SM_PA_TOP) {\n		_nsuiDibujarFondo(screen_w, faded);\n	}\n	uint32_t color = _setupTex(activeOutputTexture, faded);"),
    ("	float afw, afh;\n", "	if (screenMode != SM_PA_TOP) {\n		_nsuiDibujarFondo(screen_w, faded);\n	}\n\n	float afw, afh;\n"),
    ("	mGUIInit(&runner, \"3ds\");\n",
     "	Result nsuiRomfs = romfsInit();\n	if (R_SUCCEEDED(nsuiRomfs)) {\n		_nsuiLeer();\n	}\n	mGUIInit(&runner, \"3ds\");\n	if (R_SUCCEEDED(nsuiRomfs)) {\n		_nsuiIniciar(&runner);\n	}\n"),
    ("	Result res = romfsInit();\n", "	Result res = nsuiRomfs;\n"),
    ("	C3D_TexDelete(&outputTexture[0]);\n", "	if (nsuiFondoListo) {\n		C3D_TexDelete(&nsuiFondo);\n		nsuiFondoListo = false;\n	}\n	C3D_TexDelete(&outputTexture[0]);\n"),
])
s = (raiz / "src/platform/3ds/main.c").read_text()
(raiz / "src/platform/3ds/main.c").write_text("#include <stdio.h>\n#include <string.h>\n" + s)

# RomFS con un archivo de relleno: NSUI-Exp pone ahí el juego.
cambiar("src/platform/3ds/cia.rsf.in", [
    ("#RomFs:\n", "RomFs:\n"),
    ("  #RootPath                : romfs\n", "  RootPath                : ${PROJECT_SOURCE_DIR}/nsui_romfs\n"),
])
(raiz / "nsui_romfs").mkdir(exist_ok=True)
(raiz / "nsui_romfs/dummy").write_text("NSUI-Exp\n")
print("mGBA parchado como base de NSUI-Exp")
