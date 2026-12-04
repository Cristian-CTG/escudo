use escudo::linea::partir;

#[test]
fn quita_ruta_de_escudo_entre_comillas() {
    let l = r#""C:\Program Files\Escudo\escudo.exe" C:\Windows\System32\vssadmin.exe list shadows"#;
    assert_eq!(partir(l), (r"C:\Program Files\Escudo\escudo.exe", r"C:\Windows\System32\vssadmin.exe list shadows"));
}

#[test]
fn quita_ruta_sin_comillas() {
    assert_eq!(partir("escudo.exe vssadmin.exe delete shadows"), ("escudo.exe", "vssadmin.exe delete shadows"));
}

#[test]
fn espacios_extra_y_sin_resto() {
    assert_eq!(partir("escudo.exe    a  b"), ("escudo.exe", "a  b"));
    assert_eq!(partir("escudo.exe"), ("escudo.exe", ""));
    assert_eq!(partir(r#""C:\a b\x.exe""#), (r"C:\a b\x.exe", ""));
}
