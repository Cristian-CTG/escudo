//! Escudo: Windows lo lanza via IFEO como `escudo.exe <binario> <args>`.
use escudo::reglas::{Modo, Reglas, Veredicto};
use escudo::{aviso, instalar, lanzar, linea, procesos};
use std::process::exit;

const REGLAS_POR_DEFECTO: &str = include_str!("../reglas.toml");
const REGLAS_SISTEMA: &str = r"C:\ProgramData\Escudo\reglas.toml";

fn cargar_reglas() -> Reglas {
    // ESCUDO_REGLAS: ruta alternativa (tests y pruebas en sandbox)
    let ruta = std::env::var("ESCUDO_REGLAS").unwrap_or_else(|_| REGLAS_SISTEMA.into());
    if let Ok(s) = std::fs::read_to_string(&ruta) {
        match Reglas::desde_toml(&s) {
            Ok(r) => return r,
            Err(e) => eprintln!("escudo: {ruta} invalido ({e}); uso reglas internas"),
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
    let reglas = cargar_reglas();
    let accion = match original.trim() {
        "--instalar" => Some(instalar::instalar(&reglas.binarios(), REGLAS_POR_DEFECTO)),
        "--desinstalar" => Some(instalar::desinstalar(&reglas.binarios())),
        _ => None,
    };
    if let Some(r) = accion {
        if let Err(e) = r {
            eprintln!("escudo: {e}");
            exit(1);
        }
        exit(0);
    }
    let (bin, args) = linea::partir(original);
    if let Veredicto::Bloquear { regla } = reglas.evaluar(bin, args) {
        eprintln!("escudo: regla '{regla}' coincide con: {original}");
        if reglas.modo == Modo::Simulacion {
            aviso::notificar("simulacion", &regla, original, &[]);
        } else {
            let cadena = procesos::cadena_padres();
            let refs: Vec<(u32, &str)> = cadena.iter().map(|(p, n)| (*p, n.as_str())).collect();
            let muertos = procesos::matar(&procesos::a_matar(&refs, &reglas.lista_blanca));
            eprintln!("escudo: bloqueado; procesos terminados: {muertos:?}");
            aviso::notificar("bloqueo", &regla, original, &muertos);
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
