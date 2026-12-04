//! Escudo: Windows lo lanza via IFEO como `escudo.exe <binario> <args>`.
use escudo::reglas::{Modo, Reglas, Veredicto};
use escudo::{lanzar, linea};
use std::process::exit;

const REGLAS_POR_DEFECTO: &str = include_str!("../reglas.toml");
const REGLAS_SISTEMA: &str = r"C:\ProgramData\Escudo\reglas.toml";

fn cargar_reglas() -> Reglas {
    if let Ok(s) = std::fs::read_to_string(REGLAS_SISTEMA) {
        match Reglas::desde_toml(&s) {
            Ok(r) => return r,
            Err(e) => eprintln!("escudo: {REGLAS_SISTEMA} invalido ({e}); uso reglas internas"),
        }
    }
    Reglas::desde_toml(REGLAS_POR_DEFECTO).expect("reglas internas validas")
}

fn linea_cruda() -> String {
    // SAFETY: GetCommandLineW devuelve un puntero valido, terminado en 0, durante toda la vida del proceso.
    unsafe {
        let p = windows_sys::Win32::System::Environment::GetCommandLineW();
        let len = (0..).take_while(|&i| *p.add(i) != 0).count();
        String::from_utf16_lossy(std::slice::from_raw_parts(p, len))
    }
}

fn main() {
    let cruda = linea_cruda();
    let (_, original) = linea::partir(&cruda);
    if original.is_empty() {
        eprintln!("uso: escudo.exe <binario> [args]   (normalmente lo invoca Windows via IFEO)");
        exit(2);
    }
    let (bin, args) = linea::partir(original);
    let reglas = cargar_reglas();
    if let Veredicto::Bloquear { regla } = reglas.evaluar(bin, args) {
        eprintln!("escudo: regla '{regla}' coincide con: {original}");
        if reglas.modo == Modo::Bloqueo {
            exit(1);
        }
    }
    match lanzar::ejecutar(original) {
        Ok(c) => exit(c as i32),
        Err(e) => {
            eprintln!("escudo: {e}");
            exit(1);
        }
    }
}
