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

#[test]
fn bloqueo_mata_al_padre_y_no_ejecuta_el_comando() {
    use std::os::windows::process::CommandExt;
    // Reglas de prueba: bloquea cmd.exe con un marcador; el runner del test va en lista blanca.
    let runner = std::env::current_exe().unwrap();
    let runner = runner.file_name().unwrap().to_string_lossy();
    let dir = std::env::temp_dir().join("escudo-test");
    std::fs::create_dir_all(&dir).unwrap();
    let toml = dir.join("reglas.toml");
    std::fs::write(
        &toml,
        format!(
            "modo = \"bloqueo\"\nlista_blanca = [\"{runner}\"]\n[[regla]]\nnombre = \"prueba\"\nbinario = \"cmd.exe\"\npatron = 'escudo-prueba-malo'\n"
        ),
    )
    .unwrap();
    // cmd externo -> escudo -> (cmd interno bloqueado). Si el externo sobrevive, imprime SIGUE.
    let out = Command::new(r"C:\Windows\System32\cmd.exe")
        .raw_arg(format!(
            "/c \"\"{}\" C:\\Windows\\System32\\cmd.exe /c echo escudo-prueba-malo & echo SIGUE\"",
            env!("CARGO_BIN_EXE_escudo")
        ))
        .env("ESCUDO_REGLAS", &toml)
        .env("ESCUDO_LOG", dir.join("escudo.log"))
        .env("ESCUDO_SIN_AVISO", "1")
        .output()
        .unwrap();
    let so = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(escudo::procesos::CODIGO_MUERTE as i32), "stdout={so} stderr={}", String::from_utf8_lossy(&out.stderr));
    assert!(!so.contains("escudo-prueba-malo"), "el comando bloqueado se ejecuto");
    assert!(!so.contains("SIGUE"), "el padre sobrevivio");
}
