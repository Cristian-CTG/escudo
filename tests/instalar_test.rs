use escudo::instalar::{clave_ifeo, ordenes_instalar, ordenes_desinstalar};

#[test]
fn clave_por_binario() {
    assert_eq!(clave_ifeo("vssadmin.exe"),
        r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\vssadmin.exe");
}

#[test]
fn instalar_pone_debugger_en_cada_binario() {
    let o = ordenes_instalar(&["a.exe".into(), "b.exe".into()], r"C:\Program Files\Escudo\escudo.exe");
    assert_eq!(o.len(), 2);
    assert_eq!(o[0], vec!["add".to_string(), clave_ifeo("a.exe"), "/v".into(), "Debugger".into(),
        "/t".into(), "REG_SZ".into(), "/d".into(), r#""C:\Program Files\Escudo\escudo.exe""#.into(), "/f".into()]);
}

#[test]
fn desinstalar_solo_borra_valor_debugger() {
    let o = ordenes_desinstalar(&["a.exe".into()]);
    assert_eq!(o[0], vec!["delete".to_string(), clave_ifeo("a.exe"), "/v".into(), "Debugger".into(), "/f".into()]);
}
