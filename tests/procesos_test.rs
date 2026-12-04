use escudo::procesos::a_matar;

fn lb() -> Vec<String> {
    vec!["explorer.exe".into(), "services.exe".into()]
}

#[test]
fn mata_padres_hasta_el_primero_de_lista_blanca() {
    // escudo <- malo.exe <- cmd.exe <- explorer.exe <- (lo de arriba no se toca)
    let cadena = [(10, "malo.exe"), (20, "cmd.exe"), (30, "explorer.exe"), (40, "otro.exe")];
    assert_eq!(a_matar(&cadena, &lb()), vec![10, 20]);
}

#[test]
fn lista_blanca_sin_distinguir_mayusculas() {
    let cadena = [(10, "Explorer.EXE"), (20, "x.exe")];
    assert!(a_matar(&cadena, &lb()).is_empty());
}

#[test]
fn nunca_mata_pids_del_sistema() {
    let cadena = [(10, "malo.exe"), (4, "System"), (0, "[System Process]")];
    assert_eq!(a_matar(&cadena, &lb()), vec![10]);
}

#[test]
fn cadena_vacia() {
    assert!(a_matar(&[], &lb()).is_empty());
}
