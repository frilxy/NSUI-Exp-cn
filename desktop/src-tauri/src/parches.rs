//! Búsqueda de parches: abrir el enlace en el navegador y reconocer el parche cuando llega a
//! Descargas. Solo se lee la carpeta mientras la interfaz lo pide, y solo archivos de parche.
use serde::Serialize;
use std::path::PathBuf;
use tauri::Manager;

const LEGIBLES: [&str; 8] = ["ips", "ebp", "bps", "ups", "aps", "xdelta", "vcdiff", "zip"];
const OTROS: [&str; 2] = ["7z", "rar"];
const MAX: u64 = 64 << 20;

fn extension(nombre: &str) -> String {
    nombre.rsplit_once('.').map(|(_, e)| e.to_lowercase()).unwrap_or_default()
}

/// Abre un enlace https en el navegador del sistema, sin pasar por una consola.
#[tauri::command]
pub fn abrir_enlace(url: String) -> Result<(), String> {
    let valida = url.starts_with("https://") && url.len() < 2000 && url.bytes().all(|b| b.is_ascii_graphic() && !matches!(b, b'"' | b'\'' | b'<' | b'>' | b'`' | b'\\'));
    if !valida {
        return Err("enlace no válido".into());
    }
    #[cfg(target_os = "windows")]
    let mut c = {
        let mut c = std::process::Command::new("rundll32.exe");
        c.args(["url.dll,FileProtocolHandler", &url]);
        c
    };
    #[cfg(target_os = "macos")]
    let mut c = {
        let mut c = std::process::Command::new("open");
        c.arg(&url);
        c
    };
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let mut c = {
        let mut c = std::process::Command::new("xdg-open");
        // Dentro de un AppImage, el navegador no debe cargar las librerías del programa.
        c.arg(&url).env_remove("LD_LIBRARY_PATH").env_remove("GTK_PATH").env_remove("GIO_MODULE_DIR");
        c
    };
    c.spawn().map(|_| ()).map_err(|e| e.to_string())
}

#[derive(Serialize)]
pub struct Archivo {
    nombre: String,
    tam: u64,
    legible: bool,
}

fn descargas(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    app.path().download_dir().map_err(|e| e.to_string())
}

/// Archivos de parche que hay ahora en Descargas (sin entrar a subcarpetas).
#[tauri::command]
pub fn parches_en_descargas(app: tauri::AppHandle) -> Result<Vec<Archivo>, String> {
    let mut v = Vec::new();
    for e in std::fs::read_dir(descargas(&app)?).map_err(|e| e.to_string())?.flatten() {
        let nombre = e.file_name().to_string_lossy().into_owned();
        let ext = extension(&nombre);
        let legible = LEGIBLES.contains(&ext.as_str());
        if !legible && !OTROS.contains(&ext.as_str()) {
            continue;
        }
        match e.metadata() {
            Ok(m) if m.is_file() && m.len() > 0 && m.len() <= MAX => v.push(Archivo { nombre, tam: m.len(), legible }),
            _ => {}
        }
    }
    Ok(v)
}

/// Lee un parche de Descargas. Solo un nombre de archivo, no una ruta.
#[tauri::command]
pub fn leer_parche(app: tauri::AppHandle, nombre: String) -> Result<tauri::ipc::Response, String> {
    let simple = std::path::Path::new(&nombre).file_name().is_some_and(|f| f.to_string_lossy() == nombre.as_str());
    if !simple || nombre.contains(['/', '\\', ':']) || !LEGIBLES.contains(&extension(&nombre).as_str()) {
        return Err("nombre no válido".into());
    }
    let ruta = descargas(&app)?.join(&nombre);
    if std::fs::metadata(&ruta).map_err(|e| e.to_string())?.len() > MAX {
        return Err("es demasiado grande".into());
    }
    std::fs::read(&ruta).map(tauri::ipc::Response::new).map_err(|e| e.to_string())
}
