$o='C:\Users\User\sec\inst-prueba.txt'; $d='C:\Users\User\sec\ifeo'
New-Item -ItemType Directory -Force $d | Out-Null
Copy-Item C:\Windows\System32\cmd.exe "$d\escudoprueba.exe" -Force
"modo = ""simulacion""`n[[regla]]`nnombre = ""señuelo""`nbinario = ""escudoprueba.exe""`npatron = 'marca-instalada'" | Set-Content "$d\r.toml" -Encoding utf8
$env:ESCUDO_REGLAS="$d\r.toml"; $env:ESCUDO_SIN_AVISO='1'
$k='HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\escudoprueba.exe'
& C:\Users\User\proyectos\escudo\target\release\escudo.exe --instalar *>&1 | Out-File $o -Encoding utf8
"rc_instalar=$LASTEXITCODE debugger=$((Get-ItemProperty $k -EA 0).Debugger)" | Out-File $o -Append -Encoding utf8
$x = & "$d\escudoprueba.exe" /c echo marca-instalada; "salida=$x rc=$LASTEXITCODE" | Out-File $o -Append -Encoding utf8
"log: $(Get-Content C:\ProgramData\Escudo\escudo.log -Tail 1)" | Out-File $o -Append -Encoding utf8
"evento: $((Get-EventLog Application -Source Escudo -Newest 1).Message)" | Out-File $o -Append -Encoding utf8
& 'C:\Program Files\Escudo\escudo.exe' --desinstalar *>&1 | Out-File $o -Append -Encoding utf8
"rc_desinst=$LASTEXITCODE debugger_tras=$((Get-ItemProperty $k -EA 0).Debugger) clave_evt=$(Test-Path HKLM:\SYSTEM\CurrentControlSet\Services\EventLog\Application\Escudo)" | Out-File $o -Append -Encoding utf8
Remove-Item $k -Force -EA 0
