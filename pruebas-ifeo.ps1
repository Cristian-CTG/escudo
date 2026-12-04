$ErrorActionPreference = 'Stop'
$out = 'C:\Users\User\sec\ifeo-prueba.txt'
$d = 'C:\Users\User\sec\ifeo'; New-Item -ItemType Directory -Force $d | Out-Null
Copy-Item C:\Windows\System32\cmd.exe "$d\escudoprueba.exe" -Force
$k = 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\escudoprueba.exe'
function Medir { $t = foreach ($i in 1..10) { (Measure-Command { & "$d\escudoprueba.exe" /c exit 0 }).TotalMilliseconds }; [math]::Round((($t | Sort-Object)[1..8] | Measure-Object -Average).Average, 1) }
try {
  $sin = Medir
  New-Item $k -Force | Out-Null
  Set-ItemProperty $k Debugger 'C:\Users\User\proyectos\escudo\target\release\escudo.exe'
  $con = Medir
  $o = & "$d\escudoprueba.exe" /c 'echo IFEO-OK& exit 5'; $c = $LASTEXITCODE
  "exit=$c stdout=$o ms_sin=$sin ms_con=$con extra=$([math]::Round($con-$sin,1))" | Out-File $out -Encoding utf8
} catch { "ERROR: $_" | Out-File $out -Append -Encoding utf8 }
finally {
  Remove-Item $k -Force -ErrorAction SilentlyContinue
  "clave_borrada=$(-not (Test-Path $k))" | Out-File $out -Append -Encoding utf8
}
