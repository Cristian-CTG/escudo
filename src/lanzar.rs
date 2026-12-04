//! Ejecuta el binario real saltando IFEO (tecnica de Raccine): un proceso creado
//! con DEBUG_ONLY_THIS_PROCESS ignora el valor `Debugger` de IFEO; luego nos
//! desconectamos con DebugActiveProcessStop y esperamos a que termine.
use std::{mem, ptr};
use windows_sys::Win32::Foundation::{CloseHandle, GetLastError};
use windows_sys::Win32::System::Diagnostics::Debug::{DebugActiveProcessStop, DebugSetProcessKillOnExit};
use windows_sys::Win32::System::Threading::{
    CreateProcessW, DEBUG_ONLY_THIS_PROCESS, GetExitCodeProcess, INFINITE, PROCESS_INFORMATION,
    STARTUPINFOW, WaitForSingleObject,
};

pub fn ejecutar(linea: &str) -> Result<u32, String> {
    let mut cmd: Vec<u16> = linea.encode_utf16().chain([0]).collect();
    let mut si: STARTUPINFOW = unsafe { mem::zeroed() };
    si.cb = mem::size_of::<STARTUPINFOW>() as u32;
    let mut pi: PROCESS_INFORMATION = unsafe { mem::zeroed() };
    // SAFETY: buffers validos y terminados en 0; estructuras inicializadas a cero.
    unsafe {
        if CreateProcessW(
            ptr::null(),
            cmd.as_mut_ptr(),
            ptr::null(),
            ptr::null(),
            1,
            DEBUG_ONLY_THIS_PROCESS,
            ptr::null(),
            ptr::null(),
            &si,
            &mut pi,
        ) == 0
        {
            return Err(format!("CreateProcessW fallo (error {})", GetLastError()));
        }
        DebugSetProcessKillOnExit(0);
        DebugActiveProcessStop(pi.dwProcessId);
        WaitForSingleObject(pi.hProcess, INFINITE);
        let mut codigo = 1u32;
        GetExitCodeProcess(pi.hProcess, &mut codigo);
        CloseHandle(pi.hThread);
        CloseHandle(pi.hProcess);
        Ok(codigo)
    }
}
