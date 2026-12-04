//! Cadena de procesos padre y terminacion de los sospechosos.
use std::collections::{HashMap, HashSet};
use std::mem;
use windows_sys::Win32::Foundation::{CloseHandle, FILETIME, HANDLE, INVALID_HANDLE_VALUE};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows_sys::Win32::System::Threading::{
    GetCurrentProcessId, GetProcessTimes, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
    PROCESS_TERMINATE, TerminateProcess,
};

/// Codigo de salida con el que Escudo termina procesos (reconocible en logs).
pub const CODIGO_MUERTE: u32 = 7331;

/// PIDs a matar: recorre la cadena (padre inmediato primero) y se detiene en el
/// primer proceso de la lista blanca o en un PID del sistema (0/4).
pub fn a_matar(cadena: &[(u32, &str)], lista_blanca: &[String]) -> Vec<u32> {
    cadena
        .iter()
        .take_while(|(pid, nombre)| {
            *pid > 4 && !lista_blanca.iter().any(|b| b.eq_ignore_ascii_case(nombre))
        })
        .map(|(pid, _)| *pid)
        .collect()
}

fn creado(pid: u32) -> Option<u64> {
    // SAFETY: handle comprobado y cerrado; FILETIMEs inicializados a cero.
    unsafe {
        let h: HANDLE = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            return None;
        }
        let mut t: [FILETIME; 4] = mem::zeroed();
        let [c, e, k, u] = &mut t;
        let ok = GetProcessTimes(h, c, e, k, u) != 0;
        CloseHandle(h);
        ok.then(|| (u64::from(c.dwHighDateTime) << 32) | u64::from(c.dwLowDateTime))
    }
}

/// (pid, nombre) de los padres de este proceso, del inmediato hacia arriba.
pub fn cadena_padres() -> Vec<(u32, String)> {
    let mut mapa: HashMap<u32, (u32, String)> = HashMap::new();
    // SAFETY: snapshot comprobado y cerrado; dwSize inicializado como exige la API.
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap == INVALID_HANDLE_VALUE {
            return vec![];
        }
        let mut e: PROCESSENTRY32W = mem::zeroed();
        e.dwSize = mem::size_of::<PROCESSENTRY32W>() as u32;
        let mut ok = Process32FirstW(snap, &mut e) != 0;
        while ok {
            let len = e.szExeFile.iter().position(|&c| c == 0).unwrap_or(e.szExeFile.len());
            let nombre = String::from_utf16_lossy(&e.szExeFile[..len]);
            mapa.insert(e.th32ProcessID, (e.th32ParentProcessID, nombre));
            ok = Process32NextW(snap, &mut e) != 0;
        }
        CloseHandle(snap);
    }
    let mut cadena = vec![];
    let mut vistos = HashSet::new();
    // SAFETY: llamada sin precondiciones.
    let mut hijo = unsafe { GetCurrentProcessId() };
    while cadena.len() < 32 && vistos.insert(hijo) {
        let Some((padre, _)) = mapa.get(&hijo) else { break };
        let Some((_, nombre)) = mapa.get(padre) else { break };
        // PID reutilizado: el "padre" nacio despues del hijo -> no es su padre real.
        if let (Some(tp), Some(th)) = (creado(*padre), creado(hijo))
            && tp > th
        {
            break;
        }
        cadena.push((*padre, nombre.clone()));
        hijo = *padre;
    }
    cadena
}

/// Termina los PIDs indicados. Devuelve los que se pudieron terminar.
pub fn matar(pids: &[u32]) -> Vec<u32> {
    pids.iter()
        .copied()
        // SAFETY: handle comprobado y cerrado.
        .filter(|&pid| unsafe {
            let h = OpenProcess(PROCESS_TERMINATE, 0, pid);
            if h.is_null() {
                return false;
            }
            let ok = TerminateProcess(h, CODIGO_MUERTE) != 0;
            CloseHandle(h);
            ok
        })
        .collect()
}
