//! `--instalar` / `--desinstalar`: registra Escudo como Debugger IFEO de los binarios
//! vigilados. Usa reg.exe (auditable, sin dependencias). Requiere administrador.
use std::path::Path;
use std::process::Command;

pub const DIR_PROG: &str = r"C:\Program Files\Escudo";
pub const DIR_DATOS: &str = r"C:\ProgramData\Escudo";
const IFEO: &str = r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options";
const EVT: &str = r"HKLM\SYSTEM\CurrentControlSet\Services\EventLog\Application\Escudo";

pub fn clave_ifeo(bin: &str) -> String {
    format!(r"{IFEO}\{bin}")
}

fn v(a: &[&str]) -> Vec<String> {
    a.iter().map(|s| s.to_string()).collect()
}

pub fn ordenes_instalar(bins: &[String], exe: &str) -> Vec<Vec<String>> {
    let dato = format!("\"{exe}\"");
    bins.iter()
        .map(|b| v(&["add", &clave_ifeo(b), "/v", "Debugger", "/t", "REG_SZ", "/d", &dato, "/f"]))
        .collect()
}

pub fn ordenes_desinstalar(bins: &[String]) -> Vec<Vec<String>> {
    bins.iter().map(|b| v(&["delete", &clave_ifeo(b), "/v", "Debugger", "/f"])).collect()
}

fn reg(args: &[String]) -> bool {
    Command::new(r"C:\Windows\System32\reg.exe")
        .args(args)
        .output()
        .is_ok_and(|o| o.status.success())
}

/// Valor Debugger previo (si otro programa ya usaba IFEO, no lo pisamos).
fn debugger_previo(bin: &str) -> Option<String> {
    let o = Command::new(r"C:\Windows\System32\reg.exe")
        .args(["query", &clave_ifeo(bin), "/v", "Debugger"])
        .output()
        .ok()?;
    let s = String::from_utf8_lossy(&o.stdout);
    s.lines().find(|l| l.contains("REG_SZ")).and_then(|l| l.split("REG_SZ").nth(1)).map(|x| x.trim().to_string())
}

pub fn instalar(bins: &[String], reglas_toml: &str) -> Result<(), String> {
    let origen = std::env::current_exe().map_err(|e| e.to_string())?;
    std::fs::create_dir_all(DIR_PROG).map_err(|e| format!("{DIR_PROG}: {e} (¿ejecutas como administrador?)"))?;
    std::fs::create_dir_all(DIR_DATOS).map_err(|e| e.to_string())?;
    let exe = format!(r"{DIR_PROG}\escudo.exe");
    if !Path::new(&exe).exists() || origen != Path::new(&exe) {
        std::fs::copy(&origen, &exe).map_err(|e| format!("copiar a {exe}: {e}"))?;
    }
    let reglas = format!(r"{DIR_DATOS}\reglas.toml");
    if !Path::new(&reglas).exists() {
        std::fs::write(&reglas, reglas_toml).map_err(|e| e.to_string())?;
    }
    // Origen del Visor de eventos con la DLL de mensajes genericos de .NET (%1 = texto).
    reg(&v(&["add", EVT, "/v", "EventMessageFile", "/t", "REG_EXPAND_SZ", "/d",
        r"%SystemRoot%\Microsoft.NET\Framework64\v4.0.30319\EventLogMessages.dll", "/f"]));
    for (b, orden) in bins.iter().zip(ordenes_instalar(bins, &exe)) {
        match debugger_previo(b) {
            Some(p) if !p.to_lowercase().contains("escudo") => {
                println!("  omitido {b}: ya tiene Debugger '{p}'");
                continue;
            }
            _ => {}
        }
        if !reg(&orden) {
            return Err(format!("no se pudo escribir IFEO de {b} (¿administrador?)"));
        }
        println!("  vigilando {b}");
    }
    println!("Instalado en {exe}. Reglas: {reglas}");
    Ok(())
}

pub fn desinstalar(bins: &[String]) -> Result<(), String> {
    for (b, orden) in bins.iter().zip(ordenes_desinstalar(bins)) {
        // Solo borra si el Debugger es nuestro.
        if debugger_previo(b).is_some_and(|p| p.to_lowercase().contains("escudo")) {
            if !reg(&orden) {
                return Err(format!("no se pudo borrar IFEO de {b} (¿administrador?)"));
            }
            println!("  liberado {b}");
        }
    }
    reg(&v(&["delete", EVT, "/f"]));
    println!("Desinstalado. Se conservan {DIR_DATOS} (log y reglas) y {DIR_PROG}.");
    Ok(())
}
