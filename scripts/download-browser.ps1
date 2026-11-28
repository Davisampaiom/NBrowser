$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
$browserDir = Join-Path $root "browser"
New-Item -ItemType Directory -Force -Path $browserDir | Out-Null

Write-Host "Consultando a versão Stable do Chrome for Testing..."
$meta = Invoke-RestMethod "https://googlechromelabs.github.io/chrome-for-testing/last-known-good-versions-with-downloads.json"
$url = ($meta.channels.Stable.downloads.chrome | Where-Object { $_.platform -eq "win64" }).url
if (-not $url) { throw "Não foi encontrado pacote win64." }

$zip = Join-Path $env:TEMP "nexus-chrome-win64.zip"
Write-Host "Baixando Chrome for Testing. O pacote é grande..."
Invoke-WebRequest -Uri $url -OutFile $zip
$temp = Join-Path $env:TEMP "nexus-chrome-extract"
if (Test-Path $temp) { Remove-Item $temp -Recurse -Force }
Expand-Archive -Path $zip -DestinationPath $temp -Force
$source = Join-Path $temp "chrome-win64"
if (Test-Path $browserDir) { Get-ChildItem $browserDir -Force | Remove-Item -Recurse -Force }
Copy-Item (Join-Path $source "*") $browserDir -Recurse -Force
Remove-Item $zip -Force
Remove-Item $temp -Recurse -Force
Write-Host "Concluído. Chromium portátil instalado em: $browserDir"
Write-Host "Execute NexusBrowser.exe ou cargo run."
