/// Separa la linea de comandos cruda de Windows en (programa, resto).
/// El programa se devuelve sin comillas; el resto se conserva tal cual
/// (solo sin espacios iniciales) para pasarlo intacto al binario real.
pub fn partir(l: &str) -> (&str, &str) {
    let l = l.trim_start();
    let (prog, resto) = match l.strip_prefix('"') {
        Some(s) => match s.find('"') {
            Some(i) => (&s[..i], &s[i + 1..]),
            None => (s, ""),
        },
        None => match l.find(char::is_whitespace) {
            Some(i) => (&l[..i], &l[i..]),
            None => (l, ""),
        },
    };
    (prog, resto.trim_start())
}
