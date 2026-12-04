# Escudo — sustituto de Raccine en Rust (plan)

> **Para Hermes:** implementar tarea a tarea con TDD (test-driven-development + rust-patterns). Repo nuevo en Cristian-CTG.

**Objetivo:** bloquear lo que hace casi todo ransomware antes de cifrar: borrar copias de sombra, desactivar la recuperación y el catálogo de backups. Un .exe pequeño, sin servicio residente, 0 MB en reposo.

**Arquitectura:** igual que Raccine. Se registra como `Debugger` en *Image File Execution Options* (IFEO) de los binarios vigilados. Windows lanza `escudo.exe <binario> <args>` en lugar del binario. Escudo evalúa la línea de comandos contra reglas TOML:
- inofensiva → lanza el binario real (saltando IFEO) y devuelve su código de salida;
- maliciosa → no lo lanza, mata la cadena de procesos padre (salvo lista blanca), registra evento y avisa.

**Stack:** Rust estable, crate `windows` (Win32), `serde` + `toml`, `regex`. Sin runtime async, sin dependencias pesadas. Binario objetivo < 2 MB.

---

## Qué intercepta (v1)

| Binario | Patrón malicioso (ejemplos) |
|---|---|
| `vssadmin.exe` | `delete shadows`, `resize shadowstorage` (tamaño mínimo) |
| `wmic.exe` | `shadowcopy delete` |
| `wbadmin.exe` | `delete catalog`, `delete systemstatebackup` |
| `bcdedit.exe` | `recoveryenabled no`, `bootstatuspolicy ignoreallfailures` |
| `diskshadow.exe` | `delete shadows` |

`powershell.exe` **no** se intercepta en v1: añadiría latencia a cada arranque de PowerShell (lo usas mucho en desarrollo). El borrado vía PowerShell/WMI lo deja registrado Sysmon. Se puede evaluar en v2 con medición.

## Comportamiento al detectar
1. No ejecuta el binario. Código de salida 1.
2. Recorre los procesos padre (Toolhelp32) y mata los que no estén en la lista blanca (`explorer.exe`, `services.exe`, `svchost.exe`, `wininit.exe`, terminales y IDEs configurables).
3. Escribe en el Visor de eventos (origen `Escudo`) y en `C:\ProgramData\Escudo\escudo.log`.
4. Aviso en pantalla (`WTSSendMessage`, igual que `msg`).
5. **Modo simulación** (`modo = "simulacion"`): solo registra y avisa, no mata ni bloquea. Por defecto la primera semana.

## Estructura del repo `escudo/`
```
Cargo.toml
reglas.toml                 # patrones y lista blanca (se copia a ProgramData)
src/main.rs                 # args -> decidir -> actuar
src/reglas.rs               # carga TOML, evalua linea de comandos (puro, testeable)
src/procesos.rs             # cadena de padres + kill (Win32)
src/lanzar.rs               # ejecutar binario real saltando IFEO
src/aviso.rs                # Event Log + log fichero + WTSSendMessage
src/instalar.rs             # escudo --instalar / --desinstalar (claves IFEO)
tests/reglas_test.rs        # casos maliciosos y benignos reales
```

## Tareas
1. **Repo + esqueleto.** `cargo new escudo`, CI local (`cargo test`, `cargo clippy -D warnings`). Commit.
2. **`reglas.rs` (TDD, sin Win32).** Normalizar línea de comandos (minúsculas, comillas, espacios, `/` vs `-`, `^` de cmd). Tests con los comandos reales usados por LockBit, Conti, Ryuk, BlackCat (documentados en Raccine y en signature-base) y benignos (`vssadmin list shadows`, `bcdedit /enum`, `wmic os get caption`). Objetivo: 100 % de casos pasan.
3. **`lanzar.rs`.** Ejecutar el binario real sin volver a caer en IFEO: `CreateProcessW` con `DEBUG_ONLY_THIS_PROCESS` + `DebugActiveProcessStop` (técnica de Raccine). Heredar stdin/stdout/stderr y devolver el código de salida. Test: `escudo.exe C:\Windows\System32\vssadmin.exe list shadows` produce la misma salida que el original.
4. **`procesos.rs`.** Cadena de padres por PID con Toolhelp32; kill con `TerminateProcess`. Test de integración: un `.bat` hijo que llama a `vssadmin delete shadows /all /quiet` → el `.bat` muere, nada se borra.
5. **`aviso.rs`.** Registrar origen de Event Log, escribir log, aviso en pantalla.
6. **`instalar.rs`.** `--instalar` copia a `C:\Program Files\Escudo\`, crea `HKLM\...\Image File Execution Options\<bin>\Debugger`, guarda copia de las claves previas. `--desinstalar` las restaura. Requiere admin.
7. **Prueba en VM, no en tu PC.** VM de Windows con copias de sombra reales: correr las muestras de comando (no malware real) y comprobar que las sombras siguen ahí (`vssadmin list shadows`).
8. **Instalación en tu PC en modo simulación.** Una semana: revisar `escudo.log` buscando falsos positivos de herramientas de desarrollo o juegos.
9. **Pasar a modo bloqueo** y añadir regla de Sysmon/YARA que alerte si alguien borra las claves IFEO de Escudo.

## Validación de cierre
- `cargo test` verde, clippy limpio.
- En VM: 5/5 binarios interceptados, comandos benignos funcionan igual que sin Escudo, las sombras sobreviven.
- Latencia añadida por llamada < 20 ms (medido con `Measure-Command`).
- RAM en reposo: 0 (no hay proceso residente).

## Riesgos y límites (honestos)
- **Se puede esquivar:** un ransomware que copie `vssadmin.exe` con otro nombre o use la API COM de VSS directamente no pasa por IFEO. Raccine tenía el mismo límite. Por eso Sysmon sigue siendo la red de seguridad.
- **Requiere copias de sombra para tener valor:** hoy hay que comprobar si la Protección del sistema está activada en C: (en un Windows modificado probablemente no). Sin sombras, Escudo protege algo que no existe → tarea 0 antes de nada.
- Un falso positivo en modo bloqueo puede matar una terminal/IDE: por eso la lista blanca y la semana en simulación.
- IFEO es una técnica que algunos anti-cheat miran; validar con Vanguard en la tarea 8.

## Preguntas para Cristian
1. ¿Nombre `escudo` y repo público en Cristian-CTG, o privado?
2. ¿Activamos la Protección del sistema (copias de sombra) en C:? Usa ~3-5 % del disco.
3. ¿Hay una VM de Windows disponible para la prueba (Hyper-V/VirtualBox), o la monto?
