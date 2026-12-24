# Gera as imagens do README a partir de art.html, usando o Edge já instalado no Windows.
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
$out = Resolve-Path "$PSScriptRoot\..\..\docs\readme"
$temp = Join-Path $env:TEMP "tensora-readme-$PID"
New-Item -ItemType Directory $temp | Out-Null
$edge = "${env:ProgramFiles(x86)}\Microsoft\Edge\Application\msedge.exe"
$page = ([Uri]"$PSScriptRoot\art.html").AbsoluteUri
$options = '--headless', '--disable-gpu', '--allow-file-access-from-files', '--hide-scrollbars', '--force-device-scale-factor=1',
  '--default-background-color=00000000', '--window-size=1300,1150', '--virtual-time-budget=3000',
  "--user-data-dir=`"$temp\perfil`"", "--screenshot=`"$temp\art.png`"", $page
Start-Process $edge $options -Wait
$art = [Drawing.Bitmap]::new("$temp\art.png")
$parts = @{ name = 'banner'; y = 0; w = 1280; h = 420 }, @{ name = 'discover'; y = 440; w = 320; h = 180 },
  @{ name = 'clone'; y = 640; w = 320; h = 180 }, @{ name = 'achievements'; y = 840; w = 320; h = 180 }
foreach ($part in $parts) {
  $image = $art.Clone([Drawing.Rectangle]::new(0, $part.y, $part.w, $part.h), $art.PixelFormat)
  $image.Save("$out\$($part.name).png", [Drawing.Imaging.ImageFormat]::Png)
  $image.Dispose()
}
$art.Dispose()
Remove-Item -Recurse -Force $temp -ErrorAction SilentlyContinue
