# =====================================================================
#  Pruebas de OfficeGo · la lógica que no necesita Windows
#  Se pueden correr en cualquier sitio con PowerShell:  pwsh test.ps1
# =====================================================================
$ErrorActionPreference = 'Stop'
if (-not $env:TEMP) { $env:TEMP = '/tmp' }

. "$PSScriptRoot/src/1-catalogo.ps1"
. "$PSScriptRoot/src/2-motor.ps1"
. "$PSScriptRoot/src/2b-recomendacion.ps1"
$script:TRABAJO = Join-Path $env:TEMP 'OfficeGo-pruebas'

$fallos = 0
function Comprobar($nombre, $condicion, $detalle = '') {
  if ($condicion) { Write-Host "  ok   $nombre" -ForegroundColor Green }
  else { Write-Host "  FALLA $nombre  $detalle" -ForegroundColor Red; $script:fallos++ }
}

Write-Host "`nCATÁLOGO" -ForegroundColor Cyan
Comprobar 'hay 6 versiones' ($PRODUCTOS.Count -eq 6) "son $($PRODUCTOS.Count)"
Comprobar 'todas tienen vía ODT o C2R' (-not ($PRODUCTOS | Where-Object { $_.Via -notin 'ODT','C2R' }))
Comprobar 'las de ODT llevan canal' (-not ($PRODUCTOS | Where-Object { $_.Via -eq 'ODT' -and -not $_.Canal }))
Comprobar 'las de C2R llevan versión' (-not ($PRODUCTOS | Where-Object { $_.Via -eq 'C2R' -and -not $_.Version }))
Comprobar 'toda edición del catálogo está definida' (
  -not ($PRODUCTOS | ForEach-Object { $_.Ediciones.Keys } | Where-Object { -not $EDICIONES[$_] }))
Comprobar 'ninguna edición inventa aplicaciones' (
  -not ($EDICIONES.Values | ForEach-Object { $_.Apps } | Where-Object { -not $APLICACIONES[$_] }))

Write-Host "`nEDICIONES" -ForegroundColor Cyan
Comprobar 'Standard no trae Access'   ('Access'  -notin $EDICIONES.Standard.Apps)
Comprobar 'ProPlus sí trae Access'    ('Access'  -in    $EDICIONES.ProPlus.Apps)
Comprobar 'Personal no trae Outlook'  ('Outlook' -notin $EDICIONES.Personal.Apps)
Comprobar 'HomeBusiness no trae Publisher' ('Publisher' -notin $EDICIONES.HomeBusiness.Apps)

Write-Host "`nAPLICACIONES SEGÚN LA VÍA" -ForegroundColor Cyan
$p2021 = Get-Producto '2021'
$p2016 = Get-Producto '2016'
Comprobar 'por ODT se pueden elegir apps'  ((Get-AppsDeEdicion $p2021 'ProPlus').Count -gt 0)
Comprobar 'por C2R no se puede elegir'     ((Get-AppsDeEdicion $p2016 'ProPlus').Count -eq 0)

Write-Host "`nCONFIGURATION.XML" -ForegroundColor Cyan
$ruta = New-ConfiguracionXml $p2021 'ProPlus' 'es-es' '64' @('Word','Excel') @()
$xml = [xml](Get-Content $ruta -Raw)
$prod = $xml.Configuration.Add.Product | Select-Object -First 1
Comprobar 'es XML válido'            ($null -ne $xml)
Comprobar 'Product ID correcto'      ($prod.ID -eq 'ProPlus2021Volume') $prod.ID
Comprobar 'canal correcto'           ($xml.Configuration.Add.Channel -eq 'PerpetualVL2021')
Comprobar 'arquitectura correcta'    ($xml.Configuration.Add.OfficeClientEdition -eq '64')
Comprobar 'idioma correcto'          ($prod.Language.ID -eq 'es-es')
$fuera = @($prod.ExcludeApp.ID)
Comprobar 'PowerPoint excluido si no se pidió' ('PowerPoint' -in $fuera)
Comprobar 'Word NO excluido'         ('Word'  -notin $fuera)
Comprobar 'Excel NO excluido'        ('Excel' -notin $fuera)
Comprobar 'Access excluido'          ('Access' -in $fuera)
Comprobar 'no se excluye nada inventado' (
  -not ($fuera | Where-Object { $_ -notin @('Access','Excel','Groove','Lync','OneDrive','OneNote',
        'Outlook','OutlookForWindows','PowerPoint','Publisher','Teams','Word') }))

Write-Host "`nCOMPLEMENTOS" -ForegroundColor Cyan
$ruta2 = New-ConfiguracionXml $p2021 'ProPlus' 'es-es' '64' @('Word') @('VisioPro','ProjectPro')
$xml2 = [xml](Get-Content $ruta2 -Raw)
$ids = @($xml2.Configuration.Add.Product.ID)
Comprobar 'Visio se añade como producto aparte'   ('VisioPro2021Volume'   -in $ids) ($ids -join ',')
Comprobar 'Project se añade como producto aparte' ('ProjectPro2021Volume' -in $ids)
Comprobar 'son tres productos en total' ($ids.Count -eq 3) "son $($ids.Count)"

Write-Host "`nLEER UN CONFIGURATION.XML" -ForegroundColor Cyan
$leido = Read-ConfiguracionXml ([IO.File]::ReadAllText((New-ConfiguracionXml $p2021 'Standard' 'en-us' '32' @('Word','Excel') @('VisioPro'))))
Comprobar 'vuelven la versión y la edición' ($leido.Producto -eq '2021' -and $leido.Edicion -eq 'Standard') "$($leido.Producto) $($leido.Edicion)"
Comprobar 'vuelven el idioma y los bits'   ($leido.Idioma -eq 'en-us' -and $leido.Bits -eq '32') "$($leido.Idioma) $($leido.Bits)"
Comprobar 'vuelven solo las apps marcadas' ((@($leido.Apps) -join ',') -eq 'Word,Excel') (@($leido.Apps) -join ',')
Comprobar 'vuelven los complementos'       ((@($leido.Complementos) -join ',') -eq 'VisioPro') (@($leido.Complementos) -join ',')
Comprobar 'sin una versión conocida no inventa' ($null -eq (Read-ConfiguracionXml '<Configuration><Add><Product ID="VisioPro2021Volume" /></Add></Configuration>'))

Write-Host "`nESTADO DE LA LICENCIA" -ForegroundColor Cyan
$kms = Read-EstadoLicencia @('LICENSE NAME: Office 21, Office21ProPlus2021VL_KMS_Client_AE edition', 'LICENSE DESCRIPTION: Office 21, VOLUME_KMSCLIENT channel', 'LICENSE STATUS:  ---LICENSED---', 'Last 5 characters of installed product key: 6F7TH')
Comprobar 'lee que está activado'       ($kms.Activado -eq $true)
Comprobar 'lee el tipo de licencia'     ($kms.Tipo -eq 'kms') $kms.Tipo
Comprobar 'lee el final de la clave'    ($kms.UltimosCinco -eq '6F7TH') $kms.UltimosCinco
Comprobar 'distingue tienda, MAK y 365' ((Get-TipoLicencia 'Office 16, RETAIL channel') -eq 'retail' -and (Get-TipoLicencia 'Office 16, VOLUME_MAK channel') -eq 'mak' -and (Get-TipoLicencia 'Office 16, TIMEBASED_SUB channel') -eq 'subscription')
$sinNada = Read-EstadoLicencia @('---Processing--------------------------', '---Exiting-----------------------------')
Comprobar 'sin datos no inventa nada'   (-not $sinNada.Activado -and -not $sinNada.Tipo -and -not $sinNada.UltimosCinco)

Write-Host "`nRECOMENDACIÓN" -ForegroundColor Cyan
# ─── Office instalado, leído con el catálogo
$d = Get-OfficeDescrito 'ProPlus2024Volume,VisioPro2024Volume' '16.0.17932.21056'
Comprobar 'una suite de volumen da versión y edición' ($d.Producto -eq '2024' -and $d.Edicion -eq 'ProPlus') "$($d.Producto) $($d.Edicion)"
Comprobar 'y su complemento aparte'                  (($d.Complementos -join ',') -eq 'VisioPro')
$d = Get-OfficeDescrito 'O365BusinessRetail' '16.0.17932.21056'
Comprobar '365 Business se reconoce'                 ($d.Producto -eq '365' -and $d.Edicion -eq 'Business')
$d = Get-OfficeDescrito 'ProPlusRetail' '15.0.5589.1001'
Comprobar 'un Retail 15.x es 2013'                   ($d.Producto -eq '2013') $d.Producto
$d = Get-OfficeDescrito 'ProPlusRetail' '16.0.4266.1001'
Comprobar 'un Retail 16.x es 2016'                   ($d.Producto -eq '2016') $d.Producto
$d = Get-OfficeDescrito 'ExcelVolume,PowerPointVolume,WordVolume' '16.0.20430.20182'
Comprobar 'las aplicaciones sueltas se nombran'      (($d.Apps -join ',') -eq 'Excel,PowerPoint,Word') ($d.Apps -join ',')
Comprobar 'sin año ni suite no se inventa versión'   ($null -eq $d.Producto -and $null -eq $d.Edicion)
$d = Get-OfficeDescrito 'Word2019Volume' '16.0.10417.20030'
Comprobar 'una app suelta con año toma la versión'   ($d.Producto -eq '2019' -and ($d.Apps -join ',') -eq 'Word')

function EquipoFalso($build, $ram, $libre, $gpu = 'NVIDIA GeForce GTX 1650', $bits = '64') {
  [pscustomobject]@{
    Build = "$build.1"; RamGB = $ram; Bits = $bits; GPU = $gpu; Defender = $false
    Discos = @([pscustomobject]@{ Letra='C:'; LibreGB=$libre; Sistema=$true })
  }
}
Comprobar 'Windows 11 moderno -> 2024' ((Get-Recomendacion (EquipoFalso 22631 16 200)).Clave -eq '2024')
Comprobar 'Windows 10 22H2   -> 2024' ((Get-Recomendacion (EquipoFalso 19045 16 200)).Clave -eq '2024')
Comprobar 'Windows 10 1909   -> 2021' ((Get-Recomendacion (EquipoFalso 18363 16 200)).Clave -eq '2021')
Comprobar 'Windows 10 1507   -> 2019' ((Get-Recomendacion (EquipoFalso 10240 16 200)).Clave -eq '2019')
Comprobar 'Windows 7         -> 2016' ((Get-Recomendacion (EquipoFalso  7601 16 200)).Clave -eq '2016')
Comprobar 'poca RAM manda sobre todo -> 2016' ((Get-Recomendacion (EquipoFalso 22631 3 200)).Clave -eq '2016')
Comprobar 'poco disco genera aviso' (
  (Get-Recomendacion (EquipoFalso 22631 16 2)).Avisos.Tipo -contains 'error')
Comprobar 'equipo holgado no genera avisos' (
  (Get-Recomendacion (EquipoFalso 22631 16 200)).Avisos.Count -eq 0)
$codigos = @(22631, 18363, 10240, 7601 | ForEach-Object { (Get-Recomendacion (EquipoFalso $_ 16 200)).Codigo })
Comprobar 'cada motivo lleva su código' (($codigos -join ',') -eq 'latest,win10Before22H2,win10Early,beforeWin10') ($codigos -join ',')
Comprobar 'poca RAM tiene su código' ((Get-Recomendacion (EquipoFalso 22631 3 200)).Codigo -eq 'lowMemory')
$todos = (Get-Recomendacion (EquipoFalso 22631 3 2 'Microsoft Basic Display Adapter' '32')).Avisos
Comprobar 'todo aviso lleva código' (@($todos | Where-Object { -not $_.Codigo }).Count -eq 0) "$($todos.Count) avisos"
Comprobar 'el de disco dice cuánto queda' (($todos | Where-Object Codigo -eq 'lowDisk').Datos.freeGb -eq 2)

Write-Host "`nTARJETA GRÁFICA" -ForegroundColor Cyan
Comprobar 'detecta NVIDIA' ((Get-MarcaGrafica 'NVIDIA GeForce RTX 4060').Marca -eq 'NVIDIA')
Comprobar 'detecta AMD'    ((Get-MarcaGrafica 'AMD Radeon RX 6600').Marca -eq 'AMD')
Comprobar 'detecta Intel'  ((Get-MarcaGrafica 'Intel UHD Graphics 630').Marca -eq 'Intel')
Comprobar 'detecta la falta de controlador' (
  (Get-MarcaGrafica 'Microsoft Basic Display Adapter').Marca -eq 'Sin controlador')
Comprobar 'HD 4400 se marca como antigua' (Test-GraficaAntigua (EquipoFalso 19045 8 100 'Intel HD Graphics 4400'))
Comprobar 'RTX 4060 no se marca como antigua' (-not (Test-GraficaAntigua (EquipoFalso 19045 8 100 'NVIDIA GeForce RTX 4060')))

Write-Host "`nDESINSTALAR" -ForegroundColor Cyan
$xml3 = [xml](Get-Content (New-XmlDesinstalar) -Raw)
Comprobar 'el XML quita todo' ($xml3.Configuration.Remove.All -eq 'TRUE')

Write-Host "`nMODO SILENCIOSO" -ForegroundColor Cyan
$conVentana = [xml](Get-Content (New-ConfiguracionXml $p2021 'ProPlus' 'es-es' '64' @('Word') @() $false) -Raw)
$sinVentana = [xml](Get-Content (New-ConfiguracionXml $p2021 'ProPlus' 'es-es' '64' @('Word') @() $true)  -Raw)
Comprobar 'normal enseña la ventana de Microsoft' ($conVentana.Configuration.Display.Level -eq 'Full')
Comprobar 'silencioso la esconde'                 ($sinVentana.Configuration.Display.Level -eq 'None')
Comprobar 'desinstalar silencioso también' (
  ([xml](Get-Content (New-XmlDesinstalar $true) -Raw)).Configuration.Display.Level -eq 'None')

Write-Host "`nLÍNEA DE ÓRDENES" -ForegroundColor Cyan
. "$PSScriptRoot/src/7-arranque.ps1"
# Lo que se le repite a la copia elevada tiene que ser lo que pidió el usuario
$script:INVOCADO = [ordered]@{ Instalar = '2021'; Apps = @('Word','Excel'); Silencioso = $true }
$linea = Get-LineaArgumentos
Comprobar 'repite el producto'         ($linea -match '-Instalar "2021"')
Comprobar 'la lista de apps va con comas' ($linea -match '-Apps Word,Excel')
Comprobar 'los interruptores van sueltos' ($linea -match '-Silencioso(\s|$)')
$script:INVOCADO = [ordered]@{ Activar = $false }
Comprobar 'un interruptor apagado no se repite' ((Get-LineaArgumentos) -eq '')

if (Test-Path "$PSScriptRoot/OfficeGo.ps1") {
  $ast = [System.Management.Automation.Language.Parser]::ParseFile(
    "$PSScriptRoot/OfficeGo.ps1", [ref]$null, [ref]$null)
  Comprobar 'el script montado admite parámetros' (
    $ast.ParamBlock -and $ast.ParamBlock.Parameters.Count -ge 8)
  Comprobar 'admite -Instalar' (
    $ast.ParamBlock.Parameters.Name.VariablePath.UserPath -contains 'Instalar')
}

Write-Host "`nCLAVE DE PRODUCTO" -ForegroundColor Cyan
Comprobar 'una clave corta ni se intenta' ((Set-ClaveProducto 'ABC').Motivo -eq 'invalidKey')
function Get-RutaOspp { 'ospp.vbs' }
$script:ordenes = @()
function cscript { $script:ordenes += , ($args -join ' '); if ($args[-1] -eq '/act') { '<Product activation successful>' } else { '<Product key installation successful>' } }
$r = Set-ClaveProducto 'abcde fghij-klmno.pqrst uvwxy'
Comprobar 'la clave se aplica' $r.Ok
Comprobar 'va con guiones y en mayúsculas' ($script:ordenes[0] -match '/inpkey:ABCDE-FGHIJ-KLMNO-PQRST-UVWXY$') $script:ordenes[0]
Comprobar 'después se activa' ($script:ordenes[1] -match '/act$') $script:ordenes[1]
function cscript { if ($args[-1] -eq '/act') { 'ERROR CODE: 0xC004F074' } else { '<Product key installation successful>' } }
$r = Set-ClaveProducto ('A' * 25)
Comprobar 'si Microsoft no la activa se avisa' (-not $r.Ok -and $r.Motivo -eq 'activationFailed') $r.Motivo
Comprobar 'con lo que respondió' ($r.Salida -match '0xC004F074') $r.Salida
function cscript { 'ERROR CODE: 0xC004F050' }
Comprobar 'una clave rechazada lo dice' ((Set-ClaveProducto ('A' * 25)).Motivo -eq 'keyRejected')
Remove-Item function:cscript

Write-Host "`nINSTALADOR SIN CONEXIÓN" -ForegroundColor Cyan
function Get-SetupODT {
  New-Item -ItemType Directory -Force -Path $script:TRABAJO | Out-Null
  $f = Join-Path $script:TRABAJO 'setup.exe'; Set-Content $f 'setup'; $f
}
function Start-Process { $script:lanzado = $args -join ' ' }
$destino = Join-Path $script:TRABAJO 'Copia & otra'
Start-DescargaSinConexion $p2021 'ProPlus' 'es-es' '64' @('Word') @() $destino $null | Out-Null
Comprobar 'deja setup.exe en la carpeta' (Test-Path -LiteralPath (Join-Path $destino 'setup.exe'))
Comprobar 'deja instalar.cmd' (Test-Path -LiteralPath (Join-Path $destino 'instalar.cmd'))
$viaja = [xml](Get-Content -LiteralPath (Join-Path $destino 'configuration.xml') -Raw)
Comprobar 'el XML que viaja no lleva SourcePath' (-not $viaja.Configuration.Add.SourcePath)
$baja = [xml](Get-Content (Join-Path $script:TRABAJO 'configuration.xml') -Raw)
Comprobar 'el de la descarga apunta a la carpeta aunque lleve &' ($baja.Configuration.Add.SourcePath -eq $destino) $baja.Configuration.Add.SourcePath
Comprobar 'descarga con /download' ($script:lanzado -match '/download')
Remove-Item function:Start-Process
Remove-Item -LiteralPath $destino -Recurse -Force

Write-Host "`nLO DESCARGADO SE MIDE EN EL DISCO" -ForegroundColor Cyan
$medir = Join-Path $script:TRABAJO 'medir'
New-Item -ItemType Directory -Force -Path $medir | Out-Null
[IO.File]::WriteAllBytes((Join-Path $medir 'lleno.cab'), [byte[]]::new(3000))
$disperso = Join-Path $medir 'stream.dat'
[IO.File]::WriteAllBytes($disperso, [byte[]]::new(0))
fsutil sparse setflag $disperso | Out-Null
$fs = [IO.File]::OpenWrite($disperso); $fs.SetLength(10MB); $fs.Close()
$medida = Get-DescargaEnDisco $medir
Comprobar 'el total suma el tamaño de cada archivo' ($medida.Total -eq (10MB + 3000)) $medida.Total
Comprobar 'un archivo disperso vacío no cuenta como descargado' ($medida.Hecho -lt 1MB) $medida.Hecho
Comprobar 'una carpeta que no existe da cero' ((Get-DescargaEnDisco (Join-Path $medir 'no')).Total -eq 0)
$xmlOrigen = Join-Path $medir 'origen.xml'
[IO.File]::WriteAllText($xmlOrigen, '<Configuration><Add OfficeClientEdition="64"></Add></Configuration>')
Add-OrigenAlXml $xmlOrigen 'C:\Uno & Dos'
Comprobar 'el origen va escapado en el XML' (([xml](Get-Content $xmlOrigen -Raw)).Configuration.Add.SourcePath -eq 'C:\Uno & Dos')

Write-Host "`nOFFICE 2016 Y 2013" -ForegroundColor Cyan
function Invoke-Descarga { param($Url, $Destino, $AlAvanzar) $script:pedida = $Url; $Destino }
function Start-Process { }
Start-InstalacionC2R $p2016 'ProPlus' 'es-es' '32' $null | Out-Null
Comprobar 'a 32 bits se pide platform=x86' ($script:pedida -match 'platform=x86&') $script:pedida
Start-InstalacionC2R $p2016 'ProPlus' 'es-es' '64' $null | Out-Null
Comprobar 'a 64 bits se pide platform=x64' ($script:pedida -match 'platform=x64&') $script:pedida
Remove-Item function:Start-Process, function:Invoke-Descarga

Write-Host "`nACTIVACIÓN CON MAS" -ForegroundColor Cyan
# El lanzador de massgrave trae el commit y la huella del MAS que toca bajar,
# y Get-MAS los busca ahí. Esto vigila que sigan estando donde se buscan.
$lanzador = @'
$URLs = @(
    'https://raw.githubusercontent.com/massgravel/Microsoft-Activation-Scripts/6cfd6f455ffb4983ce567231d800f08c44c39f00/MAS/All-In-One-Version-KL/MAS_AIO.cmd',
)
$releaseHash = 'FDB7D70AE8A9577C5C6B0B2947ED93E664AC4E2C7A58BBF3DB9ABE9D2F6B9F01'
'@
$datos = Get-DatosMAS $lanzador
Comprobar 'saca el commit del lanzador' ($datos.Commit -eq '6cfd6f455ffb4983ce567231d800f08c44c39f00') $datos.Commit
Comprobar 'saca la huella del lanzador' ($datos.Huella -eq 'FDB7D70AE8A9577C5C6B0B2947ED93E664AC4E2C7A58BBF3DB9ABE9D2F6B9F01') $datos.Huella
$otraCosa = Get-DatosMAS '<html><body>esto no es el lanzador</body></html>'
Comprobar 'con otra cosa no inventa commit ni huella' (-not $otraCosa.Commit -and -not $otraCosa.Huella)

Remove-Item -LiteralPath $script:TRABAJO -Recurse -Force -ErrorAction SilentlyContinue
Write-Host ""
if ($fallos) { Write-Host "$fallos prueba(s) fallando" -ForegroundColor Red; exit 1 }
Write-Host "Todas las pruebas pasan" -ForegroundColor Green
