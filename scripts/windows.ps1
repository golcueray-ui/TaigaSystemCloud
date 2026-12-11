$ErrorActionPreference = 'Stop'
Set-Location "$PSScriptRoot/.."
if (!(Test-Path build/desktop/TaigaSystemCloud.jar)) { throw "Run scripts/desktop.sh first" }
$target = "build/windows"
# jpackage needs Windows and WiX 3.x. Do not sign with development credentials.
jpackage --type exe --name TaigaSystemCloud --vendor TaigaLabs --app-version 0.1.0 `
    --description "Personal Device Ecosystem - Developed by TaigaLabs" `
    --input build/desktop --main-jar TaigaSystemCloud.jar --dest $target `
    --add-modules java.desktop --win-per-user-install --win-menu --win-shortcut
if ($LASTEXITCODE -ne 0) { throw "jpackage failed" }
$exe = Get-Item "$target/TaigaSystemCloud-0.1.0.exe"
$hash = (Get-FileHash -Algorithm SHA256 $exe.FullName).Hash.ToLowerInvariant()
"$hash  $($exe.Name)" | Set-Content -Encoding ascii "$($exe.FullName).sha256"
