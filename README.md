# Escudo

Sustituto ligero en Rust de [Raccine](https://github.com/Neo23x0/Raccine) (abandonado desde 2023).
Bloquea lo que hace casi todo ransomware antes de cifrar: borrar copias de sombra,
desactivar la recuperación de arranque y borrar el catálogo de backups.

- Sin proceso residente: 0 MB de RAM en reposo.
- Reglas en `reglas.toml` (regex sobre la línea de comandos normalizada).
- Modo `simulacion` (solo registra) o `bloqueo`.

## Estado

| Fase | Estado |
|---|---|
| 1. Motor de reglas + tests con comandos reales de ransomware | ✅ |
| 2. Lanzar el binario real saltando IFEO (+9 ms medidos, binario 1,4 MB) | ✅ |
| 3. Matar la cadena de procesos padre (con lista blanca y control de PID reutilizado) | ✅ |
| 4. Event Log (Application, origen Escudo, id 1000) + log TSV + aviso en pantalla | ✅ |
| 5. `--instalar` / `--desinstalar` (IFEO, origen de eventos, respeta Debugger ajenos) | ✅ |
| 6. Prueba en VM | ⏳ |

## Límites

Se puede esquivar copiando `vssadmin.exe` con otro nombre o usando la API COM de VSS.
Úsalo junto a Sysmon, no como única defensa.

## Desarrollo

```
cargo test
cargo clippy --all-targets -- -D warnings
```

Licencia: MIT.
