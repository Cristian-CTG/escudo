use escudo::reglas::{Reglas, Veredicto};

fn reglas() -> Reglas {
    Reglas::desde_toml(include_str!("../reglas.toml")).expect("reglas.toml valido")
}

fn bloquea(bin: &str, args: &str) -> bool {
    matches!(reglas().evaluar(bin, args), Veredicto::Bloquear { .. })
}

// Comandos reales de ransomware (LockBit, Conti, Ryuk, BlackCat, WannaCry...)
#[test]
fn bloquea_comandos_de_ransomware() {
    let casos = [
        ("vssadmin.exe", "delete shadows /all /quiet"),
        ("VSSADMIN.EXE", "Delete Shadows /All /Quiet"),
        ("C:\\Windows\\System32\\vssadmin.exe", "delete  shadows   /for=c: /all"),
        ("vssadmin.exe", "resize shadowstorage /for=c: /on=c: /maxsize=401MB"),
        ("vssadmin.exe", "resize shadowstorage /for=c: /on=c: /maxsize=unbounded"),
        ("wmic.exe", "shadowcopy delete /nointeractive"),
        ("wmic.exe", "SHADOWCOPY DELETE"),
        ("wbadmin.exe", "delete catalog -quiet"),
        ("wbadmin.exe", "DELETE SYSTEMSTATEBACKUP -keepVersions:0"),
        ("bcdedit.exe", "/set {default} recoveryenabled no"),
        ("bcdedit.exe", "/set {default} bootstatuspolicy ignoreallfailures"),
        ("bcdedit.exe", "-set {default} recoveryenabled No"),
        ("diskshadow.exe", "delete shadows all"),
        ("vssadmin.exe", "de^lete sha^dows /all /quiet"), // ofuscacion con ^ de cmd
        ("vssadmin.exe", "\"delete\" \"shadows\" /all"),
    ];
    for (b, a) in casos {
        assert!(bloquea(b, a), "deberia bloquear: {b} {a}");
    }
}

#[test]
fn permite_comandos_benignos() {
    let casos = [
        ("vssadmin.exe", "list shadows"),
        ("vssadmin.exe", "list shadowstorage"),
        ("vssadmin.exe", "resize shadowstorage /for=c: /on=c: /maxsize=4%"),
        ("bcdedit.exe", "/enum"),
        ("bcdedit.exe", "/set {default} recoveryenabled yes"),
        ("wmic.exe", "os get caption"),
        ("wmic.exe", "shadowcopy list brief"),
        ("wbadmin.exe", "get versions"),
        ("diskshadow.exe", "list shadows all"),
    ];
    for (b, a) in casos {
        assert!(!bloquea(b, a), "no deberia bloquear: {b} {a}");
    }
}

#[test]
fn binario_no_vigilado_siempre_permitido() {
    assert!(!bloquea("notepad.exe", "delete shadows /all"));
}

#[test]
fn veredicto_incluye_regla() {
    match reglas().evaluar("wmic.exe", "shadowcopy delete") {
        Veredicto::Bloquear { regla } => assert!(!regla.is_empty()),
        v => panic!("esperaba Bloquear, fue {v:?}"),
    }
}

#[test]
fn toml_invalido_es_error() {
    assert!(Reglas::desde_toml("esto no es toml [[").is_err());
}
