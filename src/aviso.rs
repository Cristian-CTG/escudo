//! Registro de detecciones: fichero de log, Visor de eventos y aviso en pantalla.
//! Todo es "best effort": un fallo al avisar nunca debe impedir bloquear.
use std::io::Write;
use std::{mem, ptr};
use windows_sys::Win32::System::EventLog::{
    DeregisterEventSource, EVENTLOG_WARNING_TYPE, RegisterEventSourceW, ReportEventW,
};
use windows_sys::Win32::System::RemoteDesktop::{WTSGetActiveConsoleSessionId, WTSSendMessageW};
use windows_sys::Win32::System::SystemInformation::GetLocalTime;

pub const LOG_SISTEMA: &str = r"C:\ProgramData\Escudo\escudo.log";
pub const ID_EVENTO: u32 = 1000;

fn limpiar(s: &str) -> String {
    s.replace(['\r', '\n', '\t'], " ")
}

/// Linea TSV: fecha, modo, regla, comando, PIDs terminados.
pub fn linea_log(fecha: &str, modo: &str, regla: &str, cmd: &str, pids: &[u32]) -> String {
    format!(
        "{fecha}\t{modo}\t{}\t{}\tterminados={pids:?}\n",
        limpiar(regla),
        limpiar(cmd)
    )
}

pub fn ahora() -> String {
    // SAFETY: GetLocalTime solo escribe en la estructura.
    let t = unsafe {
        let mut t = mem::zeroed();
        GetLocalTime(&mut t);
        t
    };
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
        t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond
    )
}

fn w(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

fn escribir_log(linea: &str) {
    let ruta = std::env::var("ESCUDO_LOG").unwrap_or_else(|_| LOG_SISTEMA.into());
    if let Some(dir) = std::path::Path::new(&ruta).parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&ruta) {
        let _ = f.write_all(linea.as_bytes());
    }
}

fn evento(texto: &str) {
    let fuente = w("Escudo");
    let msg = w(texto);
    let strs = [msg.as_ptr()];
    // SAFETY: cadenas terminadas en 0 que viven durante la llamada; handle comprobado.
    unsafe {
        let h = RegisterEventSourceW(ptr::null(), fuente.as_ptr());
        if h.is_null() {
            return;
        }
        ReportEventW(h, EVENTLOG_WARNING_TYPE, 0, ID_EVENTO, ptr::null_mut(), 1, 0, strs.as_ptr(), ptr::null());
        DeregisterEventSource(h);
    }
}

fn mensaje(titulo: &str, texto: &str) {
    let (t, m) = (w(titulo), w(texto));
    let mut resp = 0;
    // SAFETY: longitudes en bytes sin el 0 final, como pide la API; bWait=0 no bloquea.
    unsafe {
        WTSSendMessageW(
            ptr::null_mut(),
            WTSGetActiveConsoleSessionId(),
            t.as_ptr(),
            ((t.len() - 1) * mem::size_of::<u16>()) as u32,
            m.as_ptr(),
            ((m.len() - 1) * mem::size_of::<u16>()) as u32,
            0x30, // MB_ICONWARNING
            30,
            &mut resp,
            0,
        );
    }
}

/// Registra una deteccion en log + Visor de eventos y avisa al usuario.
pub fn notificar(modo: &str, regla: &str, cmd: &str, pids: &[u32]) {
    let linea = linea_log(&ahora(), modo, regla, cmd, pids);
    escribir_log(&linea);
    evento(&format!("Escudo [{modo}] regla '{regla}': {}\nTerminados: {pids:?}", limpiar(cmd)));
    if std::env::var_os("ESCUDO_SIN_AVISO").is_none() {
        let accion = if modo == "bloqueo" { "BLOQUEADO" } else { "detectado (simulacion)" };
        mensaje("Escudo", &format!("Comando de ransomware {accion}:\n{}\n\nRegla: {regla}", limpiar(cmd)));
    }
}
