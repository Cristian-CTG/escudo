//! Evaluacion pura de lineas de comando contra reglas TOML. Sin Win32: testeable.
use regex::Regex;
use serde::Deserialize;

#[derive(Debug, PartialEq)]
pub enum Veredicto {
    Permitir,
    Bloquear { regla: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Modo {
    Simulacion,
    Bloqueo,
}

#[derive(Deserialize)]
struct Fichero {
    modo: Modo,
    #[serde(default)]
    lista_blanca: Vec<String>,
    regla: Vec<ReglaToml>,
}

#[derive(Deserialize)]
struct ReglaToml {
    nombre: String,
    binario: String,
    patron: String,
}

struct Regla {
    nombre: String,
    binario: String,
    patron: Regex,
}

pub struct Reglas {
    pub modo: Modo,
    pub lista_blanca: Vec<String>,
    reglas: Vec<Regla>,
}

impl Reglas {
    pub fn desde_toml(s: &str) -> Result<Self, String> {
        let f: Fichero = toml::from_str(s).map_err(|e| e.to_string())?;
        let reglas = f
            .regla
            .into_iter()
            .map(|r| {
                Ok(Regla {
                    patron: Regex::new(&r.patron).map_err(|e| format!("{}: {e}", r.nombre))?,
                    binario: r.binario.to_lowercase(),
                    nombre: r.nombre,
                })
            })
            .collect::<Result<_, String>>()?;
        Ok(Self {
            modo: f.modo,
            lista_blanca: f.lista_blanca.iter().map(|s| s.to_lowercase()).collect(),
            reglas,
        })
    }

    pub fn evaluar(&self, bin: &str, args: &str) -> Veredicto {
        let bin = nombre_binario(bin);
        let args = normalizar(args);
        self.reglas
            .iter()
            .find(|r| r.binario == bin && r.patron.is_match(&args))
            .map_or(Veredicto::Permitir, |r| Veredicto::Bloquear {
                regla: r.nombre.clone(),
            })
    }

    /// Binarios que Escudo debe vigilar (para registrar IFEO).
    pub fn binarios(&self) -> Vec<String> {
        let mut v: Vec<_> = self.reglas.iter().map(|r| r.binario.clone()).collect();
        v.sort();
        v.dedup();
        v
    }
}

/// `C:\Windows\System32\VSSADMIN.EXE` -> `vssadmin.exe`
pub fn nombre_binario(ruta: &str) -> String {
    let r = ruta.trim_matches('"');
    r.rsplit(['\\', '/']).next().unwrap_or(r).to_lowercase()
}

/// Minusculas, sin comillas ni `^`, espacios simples, opciones `-x` -> `/x`.
pub fn normalizar(args: &str) -> String {
    args.to_lowercase()
        .replace(['"', '^'], "")
        .split_whitespace()
        .map(|t| match t.strip_prefix('-') {
            Some(resto) => format!("/{resto}"),
            None => t.to_string(),
        })
        .collect::<Vec<_>>()
        .join(" ")
}
