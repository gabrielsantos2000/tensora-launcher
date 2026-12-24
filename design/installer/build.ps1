# Gera as imagens do instalador a partir de art.html, usando o Edge já instalado no Windows.
# O NSIS só aceita BMP. As medidas são o dobro das que ele mostra, para telas com zoom.
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
$out = Resolve-Path "$PSScriptRoot\..\..\apps\desktop\src-tauri\installer"
$temp = Join-Path $env:TEMP "tensora-art-$PID"
New-Item -ItemType Directory $temp | Out-Null
$edge = "${env:ProgramFiles(x86)}\Microsoft\Edge\Application\msedge.exe"
$page = ([Uri]"$PSScriptRoot\art.html").AbsoluteUri
$options = '--headless', '--disable-gpu', '--allow-file-access-from-files', '--hide-scrollbars', '--force-device-scale-factor=1',
  '--window-size=800,900', '--virtual-time-budget=3000', "--user-data-dir=`"$temp\perfil`"", "--screenshot=`"$temp\art.png`"", $page
Start-Process $edge $options -Wait
$art = [Drawing.Bitmap]::new("$temp\art.png")
foreach ($part in @{ name = 'sidebar'; y = 0; w = 328; h = 628 }, @{ name = 'header'; y = 640; w = 300; h = 114 }) {
  $area = [Drawing.Rectangle]::new(0, $part.y, $part.w, $part.h)
  $image = $art.Clone($area, [Drawing.Imaging.PixelFormat]::Format24bppRgb)
  $image.Save("$out\$($part.name).bmp", [Drawing.Imaging.ImageFormat]::Bmp)
  $image.Dispose()
}
$art.Dispose()
Remove-Item -Recurse -Force $temp -ErrorAction SilentlyContinue
