//! Prueba de extremo a extremo del binario: Escudo debe ejecutar el programa real
//! y devolver su salida y su codigo de salida sin tocarlos.
use std::process::Command;

fn escudo() -> Command {
    Command::new(env!("CARGO_BIN_EXE_escudo"))
}

#[test]
fn pasa_salida_y_codigo_del_binario_real() {
    let out = escudo()
        .args([r"C:\Windows\System32\cmd.exe", "/c", "echo hola-escudo& exit 7"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(7));
    assert!(String::from_utf8_lossy(&out.stdout).contains("hola-escudo"));
}

#[test]
fn sin_argumentos_falla_con_uso() {
    let out = escudo().output().unwrap();
    assert_eq!(out.status.code(), Some(2));
}

#[test]
fn comando_benigno_vigilado_se_ejecuta() {
    // wmic puede no existir en builds recortadas: usar bcdedit /? (no requiere admin)
    let out = escudo()
        .args([r"C:\Windows\System32\bcdedit.exe", "/?"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0));
    assert!(!out.stdout.is_empty());
}
