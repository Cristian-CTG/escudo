use escudo::aviso::linea_log;
use std::process::Command;

#[test]
fn formato_linea_log() {
    let l = linea_log("2026-12-04 10:00:00", "bloqueo", "vss-borrar-sombras", "vssadmin delete shadows", &[10, 20]);
    assert_eq!(l, "2026-12-04 10:00:00\tbloqueo\tvss-borrar-sombras\tvssadmin delete shadows\tterminados=[10, 20]\n");
}

#[test]
fn linea_log_sin_saltos_de_linea_inyectados() {
    let l = linea_log("t", "simulacion", "r", "a\r\nb\tc", &[]);
    assert_eq!(l.matches('\n').count(), 1);
    assert!(l.contains("a  b c"));
}

#[test]
fn simulacion_registra_en_log_y_ejecuta() {
    let dir = std::env::temp_dir().join("escudo-test-aviso");
    std::fs::create_dir_all(&dir).unwrap();
    let toml = dir.join("reglas.toml");
    let log = dir.join("escudo.log");
    let _ = std::fs::remove_file(&log);
    std::fs::write(&toml, "modo = \"simulacion\"\n[[regla]]\nnombre = \"prueba-log\"\nbinario = \"cmd.exe\"\npatron = 'marca-log'\n").unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_escudo"))
        .args([r"C:\Windows\System32\cmd.exe", "/c", "echo marca-log"])
        .env("ESCUDO_REGLAS", &toml)
        .env("ESCUDO_LOG", &log)
        .env("ESCUDO_SIN_AVISO", "1")
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&out.stdout).contains("marca-log"));
    let l = std::fs::read_to_string(&log).expect("log creado");
    assert!(l.contains("\tsimulacion\tprueba-log\t"), "log: {l}");
}
