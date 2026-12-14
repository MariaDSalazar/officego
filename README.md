<p align="center"><img src="app/assets/logo.svg" width="120" alt="Logo de OfficeGo"></p>

<h1 align="center">OfficeGo</h1>

<p align="center">Microsoft Office en Windows 10 y 11, directo de Microsoft y con lo que tú elijas</p>

<p align="center"><b>Español</b> · <a href="README.en.md">English</a></p>

<p align="center">
  <img src="assets/badges/rust.svg" height="28" alt="Rust 1.98">
  <img src="assets/badges/slint.svg" height="28" alt="Slint 1.19">
  <img src="assets/badges/windows.svg" height="28" alt="Windows 10 y 11">
  <img src="assets/badges/powershell.svg" height="28" alt="PowerShell 5.1">
  <img src="assets/badges/mit.svg" height="28" alt="Licencia MIT">
</p>

<p align="center"><img src="capturas/escritorio/inicio.png" width="860" alt="Inicio con el Office instalado (Word, Excel y PowerPoint activados), Office 2024 como lo que le cabe al equipo y los accesos a reparar, poner la clave y crear un instalador sin conexión"></p>

OfficeGo mira tu equipo, te dice qué versión de Office le cabe y la baja de los servidores de Microsoft con lo que marques: Word y Excel solos, la suite entera o con Visio y Project. Después la activa con tu clave, la repara si algo falla y te arma un instalador sin conexión para los demás equipos de la casa o del aula. Viene como app de escritorio, nativa en Rust y Slint, en español e inglés y que se actualiza sola, y como un script de PowerShell que funciona hasta en el portátil más viejo.

<table align="center">
  <tr>
    <td align="center"><b>6</b><br><sub>versiones de Office</sub></td>
    <td align="center"><b>7</b><br><sub>idiomas para instalar</sub></td>
    <td align="center"><b>~10 MB</b><br><sub>de memoria</sub></td>
    <td align="center"><b>0</b><br><sub>cuentas ni telemetría</sub></td>
  </tr>
</table>

<p align="center">
  <a href="https://github.com/MariaDSalazar/officego/releases/latest/download/OfficeGo-setup.exe"><b>Descargar la app</b></a> ·
  <a href="https://github.com/MariaDSalazar/officego/releases/latest/download/OfficeGo.exe"><b>Versión PowerShell</b></a> ·
  <a href="#con-un-comando"><b>Con un comando</b></a> ·
  <a href="docs/TUTORIAL.md"><b>Tutorial paso a paso</b></a> ·
  <a href="https://officego.pages.dev"><b>Página web</b></a>
</p>

## Qué trae

| | |
|:--|:--|
| **Inicio** | Tu Office con sus aplicaciones, su versión y si está activado, la versión que le cabe a tu equipo con su botón para instalarla y accesos a lo que más se usa |
| **Instalar** | Tres pasos: la versión, las aplicaciones y revisar el `configuration.xml` exacto antes de pedirle nada a Microsoft |
| **Seis versiones** | Microsoft 365, 2024, 2021, 2019, 2016 y 2013, con sus ediciones, en siete idiomas, de 64 o 32 bits, y Visio y Project como complementos |
| **Avance de verdad** | Porcentaje, velocidad y lo que falta, con el avance también en el botón de la barra de tareas; si detienes la descarga, sigue donde quedó |
| **Activar** | El estado de la licencia en palabras, con su tipo y el final de la clave, y tu clave de producto de 25 caracteres |
| **Equipo** | Windows, procesador, memoria, gráfica y discos, con la recomendación arriba y un informe para copiar |
| **Herramientas** | Reparar, crear un instalador sin conexión, ver, guardar y abrir el `configuration.xml`, abrir la carpeta de trabajo y desinstalar con cuidado |
| **Aspecto** | Tema claro, oscuro o el de Windows, en español o inglés, con atajos de teclado; la ventana se abre donde y del tamaño en que la dejaste |
| **Avisos** | Un aviso de Windows cuando una instalación termina con OfficeGo en segundo plano |
| **Actualizaciones** | Te enseña lo que trae cada versión nueva y se instala encima con un botón |
| **Versión PowerShell** | La misma recomendación en una ventana de Windows Forms, sin instalar nada, y un modo sin ventanas para aulas |

## Instalar y actualizar

- Descarga [`OfficeGo-setup.exe`](https://github.com/MariaDSalazar/officego/releases/latest/download/OfficeGo-setup.exe) y ábrelo. Se instala para tu usuario en `%LOCALAPPDATA%\OfficeGo`, sin pedir permisos, con un acceso en el menú Inicio (el del escritorio es opcional)

<p align="center"><img src="capturas/escritorio/instalador.png" width="480" alt="La bienvenida del instalador de OfficeGo, con su logo en índigo"></p>

- El instalador no está firmado, así que Windows avisa la primera vez: **Más información** → **Ejecutar de todas formas**
- Instalar Office sí necesita permisos de administrador: si abriste OfficeGo sin ellos, te ofrece **Reiniciar con permisos**
- Al abrir, OfficeGo pregunta a GitHub si hay versión nueva. Si la hay, sale una ventana con lo que trae: **Actualizar ahora** la baja, comprueba su SHA-256 y la firma de OfficeGo, se cierra, se instala encima y se vuelve a abrir; **Más tarde** deja de preguntar por esa versión
- **Ajustes** → **Buscar ahora** lo mira cuando quieras, y **Cuándo buscar** lo deja solo a mano
- ¿Sin instalar nada? [`OfficeGo-portable.exe`](https://github.com/MariaDSalazar/officego/releases/latest/download/OfficeGo-portable.exe) es la misma app en un archivo, para llevar en un USB; cuando hay versión nueva te lleva a su página

<p align="center"><img src="capturas/escritorio/actualizacion.png" width="860" alt="La ventana de una versión nueva, con lo que trae, Qué trae, Más tarde y Actualizar ahora"></p>

## Inicio

- **Su Office:** las aplicaciones que tienes, con su versión, sus bits y su idioma, y si está activado
- **Lo que le cabe a su equipo:** la versión que te conviene según los requisitos que publica Microsoft, con **Instalar** para ir directo a ella y **Ver todas**
- Accesos a **Reparar Office**, **Poner su clave** e **Instalador sin conexión**
- Avisos cuando algo importa: poco espacio, un Windows de 32 bits, una gráfica antigua o la falta de permisos
- En la barra lateral, el resumen del equipo (Windows, memoria, espacio libre y permisos), con **Pedir permisos** si OfficeGo se abrió sin ellos, y la versión nueva cuando la hay

## Instalar

<p align="center"><img src="capturas/escritorio/version.png" width="860" alt="Paso 1, Versión: las seis versiones de Office en tarjetas, con Office 2024 marcada para este equipo"></p>

1. **Versión:** las seis versiones en tarjetas, con la que le conviene a tu equipo marcada **Para este equipo**. Cada tarjeta dice cuánto pesa y qué Windows pide, y las que no corren en tu Windows quedan apagadas
2. **Aplicaciones:** la edición, el idioma de Office y la arquitectura, y solo las aplicaciones que marques. Al cambiar de edición se ajustan solas: con Standard se apaga Access, porque esa edición no lo trae. Visio y Project entran como complementos en el mismo pedido, con lo que suman
3. **Revisar:** tu elección en una frase, cuánto se descarga, el aviso de guardar lo que tengas abierto en Word, Excel o PowerPoint, y el `configuration.xml` exacto que recibirá Microsoft, con colores y botones para copiarlo o guardarlo en un archivo. **Instalar ahora** o **Solo descargar**

<table>
  <tr>
    <td width="50%"><img src="capturas/escritorio/aplicaciones.png" alt="Paso 2, Aplicaciones: edición, idioma de Office, arquitectura, Word, Excel y PowerPoint marcadas y los complementos de Visio y Project"></td>
    <td width="50%"><img src="capturas/escritorio/revisar.png" alt="Paso 3, Revisar: el resumen de Office 2024 Professional Plus y el configuration.xml con sus colores"></td>
  </tr>
</table>

- Mientras instala, un anillo con el porcentaje, los pasos con su tiempo, la velocidad y lo que falta. 2019, 2021, 2024 y 365 van en dos tiempos: primero se baja todo a `%TEMP%\OfficeGo` midiendo lo que ya está en el disco, y después se instala desde ahí
- **Detener** corta la descarga y **Reanudar** sigue donde quedó
- El botón de OfficeGo en la barra de tareas muestra el mismo avance, y si la ventana no está al frente cuando termina, Windows te avisa

## Activar

<p align="center"><img src="capturas/escritorio/activar.png" width="860" alt="Activar con Office activado y la fila de la clave de producto"></p>

- El estado de la licencia en palabras: si está activado, su tipo (por volumen, de tienda o Microsoft 365) y los últimos 5 caracteres de la clave, con **Comprobar** para mirarlo de nuevo
- Dónde encontrar tu clave: en la caja o la tarjeta de Office, en el correo de la compra o en tu cuenta de Microsoft
- **Clave de producto:** se escribe con guiones o sin ellos. Si Microsoft no activa Office, OfficeGo te dice por qué con lo que respondió
- Office 2019, 2021 y 2024 instalados con OfficeGo son de volumen: no aceptan claves de caja ni de tienda. Microsoft 365 se activa iniciando sesión en Word

## Equipo

<p align="center"><img src="capturas/escritorio/equipo.png" width="860" alt="Equipo con Office 2024 recomendado arriba y las tarjetas de sistema operativo, procesador, memoria RAM y tarjeta gráfica"></p>

- Arriba, la versión que le cabe a tu equipo con su edición e **Instalar esto**
- Una tarjeta por pieza: sistema operativo (compilación, arquitectura y PowerShell), procesador (frecuencia, núcleos e hilos y uso actual), memoria (módulos y cuánta queda libre), gráfica (marca, resolución y aceleración) y cada disco con su espacio
- **Actualizar** (o <kbd>F5</kbd>) lo vuelve a mirar y **Copiar informe** lo deja listo para pegar cuando pidas ayuda

## Herramientas

<p align="center"><img src="capturas/escritorio/herramientas.png" width="860" alt="Herramientas: reparar, crear instalador sin conexión, ver el configuration.xml, abrir la carpeta de trabajo y desinstalar"></p>

- **Reparar la instalación:** la reparación rápida de Microsoft, sin descargar nada y sin tocar tus documentos ni la licencia
- **Crear instalador sin conexión:** baja la versión elegida en Instalar a una carpeta con `setup.exe`, su `configuration.xml` e `instalar.cmd`. Copias la carpeta a otro equipo, la abres y se instala sin internet
- **Ver el configuration.xml** y **Abrir la carpeta de trabajo**, donde quedan el instalador de Microsoft y sus registros
- **Abrir un configuration.xml:** carga la elección de un archivo, uno guardado con OfficeGo o uno tuyo, y la deja lista para revisar en Instalar. Si el archivo no pide una versión que OfficeGo conozca, te lo dice
- **Desinstalar:** quita Office pero no tus documentos, y antes te pide escribir la palabra BORRAR, para que un clic sin querer no baste

## Ayuda y Ajustes

<table>
  <tr>
    <td width="50%"><img src="capturas/escritorio/ayuda.png" alt="Ayuda con la versión, quién lo hace, los enlaces y los problemas frecuentes"></td>
    <td width="50%"><img src="capturas/escritorio/ajustes.png" alt="Ajustes con el tema, el idioma, las actualizaciones y los atajos de teclado"></td>
  </tr>
</table>

- **Ayuda:** la versión, quién lo hace, el código y dónde avisar de un fallo, las respuestas a los problemas frecuentes y con qué está hecho
- **Ajustes:** el tema (el de Windows, claro u oscuro, que también cambia el ícono de la barra de título), el idioma de la app, cuándo buscar versiones nuevas y la lista de atajos

<table>
  <tr>
    <td width="50%"><img src="capturas/escritorio/inicio-claro.png" alt="Inicio en tema claro"></td>
    <td width="50%"><img src="capturas/escritorio/aplicaciones-claro.png" alt="El paso Aplicaciones en tema claro"></td>
  </tr>
</table>

| Tecla | Qué hace |
|:--|:--|
| <kbd>Ctrl</kbd> + <kbd>1</kbd> a <kbd>7</kbd> | Ir a cada pantalla del menú |
| <kbd>Ctrl</kbd> + <kbd>,</kbd> | Abrir los ajustes |
| <kbd>F5</kbd> | Volver a revisar el equipo |
| <kbd>Esc</kbd> | Cerrar una ventana de aviso |

## Versión PowerShell

<p align="center"><img src="capturas/inicio.png" width="600" alt="La versión PowerShell con la misma recomendación en una ventana de Windows Forms"></p>

La misma recomendación y el mismo motor en una ventana de Windows Forms, para equipos viejos o donde no puedes instalar programas. Activa con tu clave o con MAS, sin abrir su menú.

### Con un comando

Abre **PowerShell como administrador** (tecla <kbd>Windows</kbd>, escribe `PowerShell`, *Ejecutar como administrador*) y pega:

```powershell
irm https://raw.githubusercontent.com/MariaDSalazar/officego/main/OfficeGo.ps1 | iex
```

Si no lo abriste como administrador, lo nota, pide los permisos y se vuelve a abrir. También está en un archivo: [`OfficeGo.exe`](https://github.com/MariaDSalazar/officego/releases/latest/download/OfficeGo.exe), doble clic y listo.

<details><summary><b>Todas las opciones para instalar sin ventanas</b></summary>

```powershell
& ([scriptblock]::Create((irm https://raw.githubusercontent.com/MariaDSalazar/officego/main/OfficeGo.ps1))) -Instalar 2021 -Apps Word,Excel,PowerPoint -Silencioso -Activar
```

| Opción | Qué hace |
|---|---|
| `-Instalar` | `365` `2024` `2021` `2019` `2016` `2013` |
| `-Edicion` | `ProPlus` (por defecto), `Standard`, `Professional`, `HomeStudent`… |
| `-Apps` | `Word,Excel,PowerPoint`. Lo que no se nombre no se instala |
| `-Complementos` | `VisioPro`, `VisioStd`, `ProjectPro`, `ProjectStd` |
| `-Idioma` | `es-es` (por defecto), `es-mx`, `en-us`, `pt-br`, `fr-fr`, `de-de`, `it-it` |
| `-Bits` | `64` o `32`. Por defecto, los del Windows |
| `-Activar` | Activa al terminar. Sin `-Instalar`, solo activa |
| `-Desinstalar` | Quita Office del equipo |
| `-Silencioso` | Sin ventanas de Microsoft ni preguntas |
| `-Ayuda` | Muestra todo esto en la consola |

Con `irm | iex` no se pueden pasar opciones; por eso se usa `[scriptblock]::Create`. `OfficeGo.exe` acepta las mismas: `.\OfficeGo.exe -Instalar 2021 -Apps Word,Excel`.

</details>

## Qué versión te toca

| Versión | Necesita |
|---|---|
| Office LTSC **2024** | Windows 11, o Windows 10 versión 22H2 |
| Office LTSC **2021** | Windows 10 versión 1809 o superior |
| Office **2019** | Windows 10 |
| Office **2016** y **2013** | Windows 7 SP1 o superior |

OfficeGo necesita Windows 10 u 11, permisos de administrador para instalar, 5 GB libres en la unidad del sistema e internet (o un instalador sin conexión hecho antes).

| Vía de Microsoft | Para | ¿Se eligen aplicaciones? |
|---|---|---|
| **Office Deployment Tool** · `setup.exe /download` y `/configure` | Microsoft 365, 2024, 2021 y 2019 | Sí |
| **Click-to-Run** · `c2rsetup.officeapps.live.com` | 2016 y 2013 | No, baja la suite entera |

## Rendimiento

Medido en este equipo con la 3.0:

- La ventana sale en menos de un segundo
- Un solo proceso que usa entre 8 y 12 MB de memoria; la 2.6, hecha con Tauri, abría siete procesos que sumaban unos 200 MB
- El instalador pesa 5,4 MB y la app portable 14,7 MB, sin WebView2 ni otras dependencias

## Lo que no hace

- No pide cuentas ni manda estadísticas de uso. Lo único que sale de tu equipo, aparte de las descargas de Microsoft, es la consulta a GitHub para saber si hay versión nueva
- No baja Office de otro sitio que los servidores de Microsoft, y lo instala su propia herramienta
- No instala, activa, repara ni desinstala nada sin que lo confirmes
- No funciona en Windows 7 u 8, aunque Office 2016 y 2013 sí los admitan

## Preguntas frecuentes

<details><summary><b>¿Qué versión de OfficeGo bajo?</b></summary>
La app (<code>OfficeGo-setup.exe</code>) si tu Windows está al día: tiene la interfaz más cómoda, habla español o inglés y se actualiza sola. La versión PowerShell (<code>OfficeGo.exe</code> o el comando) si el equipo es muy viejo, si no puedes instalar programas o si vas a preparar varios equipos sin ventanas. Las dos instalan exactamente lo mismo.
</details>
<details><summary><b>Windows dice «Windows protegió su PC»</b></summary>
Sale con cualquier programa descargado que no esté firmado, y firmarlo cuesta cientos de dólares al año. Pulsa <b>Más información</b> → <b>Ejecutar de todas formas</b>. Si prefieres no bajar ningún <code>.exe</code>, usa el comando, o compila el tuyo con <code>compilar-exe.bat</code>, que usa el compilador de C# que ya trae Windows.
</details>
<details><summary><b>El antivirus bloquea la activación</b></summary>
El instalador no da problemas: descarga de Microsoft y no hace nada oculto. MAS, en la versión PowerShell, sí lo detecta Windows Defender, siempre y por diseño, como avisa su propia web. Si lo usas, pausa la protección en tiempo real, activa y vuelve a encenderla. OfficeGo te lo recuerda antes de lanzarlo.
</details>
<details><summary><b>Quiero instalar Office en un equipo sin internet</b></summary>
En un equipo con conexión, <b>Herramientas → Crear instalador sin conexión</b> baja la versión elegida a una carpeta. Copia la carpeta entera al otro equipo y abre <code>instalar.cmd</code>. Office 2016 y 2013 no se pueden bajar así: Microsoft solo los instala en línea.
</details>
<details><summary><b>Ya tengo Office instalado, ¿qué pasa si instalo otro?</b></summary>
Lo más limpio es quitar el que tienes con <b>Desinstalar</b> antes de poner otra versión: mezclar versiones de Office suele dar problemas. Si solo quieres arreglar el que ya tienes, usa <b>Reparar</b>.
</details>
<details><summary><b>La barra de progreso se queda quieta</b></summary>
Mientras Microsoft descomprime, la barra puede pararse varios minutos. Si el tiempo de abajo sigue corriendo, está trabajando.
</details>
<details><summary><b>Vengo de la 2.6, ¿pierdo algo?</b></summary>
No: la 3.0 se instala encima, en la misma carpeta, y tu Office no se toca. Solo el tema y el idioma que habías elegido vuelven a los de Windows; se cambian en <b>Ajustes</b>.
</details>

## Compilar

Necesitas Rust 1.98 con la cadena de herramientas MSVC. La interfaz es Slint 1.19, dibujada en el procesador; la lógica de Office vive en `src/*.ps1`, la misma para la app y la versión PowerShell, y la app la lanza con Windows PowerShell 5.1.

```
officego/
├── app/                La app de escritorio: Rust en src/, Slint en ui/, textos en locales/, instalador en installer/
├── src/                El motor y la versión PowerShell (catálogo, motor, recomendación, ventana y arranque)
├── OfficeGo.ps1        Se genera con build.sh a partir de src/: no se edita a mano
├── test.ps1 y prueba-*.ps1   Pruebas de la versión PowerShell
└── docs/               Tutorial, guía rápida y pruebas en máquina virtual
```

```bash
cd app
cargo run
cargo test -- --include-ignored          # 22 pruebas, una contra el motor real
cargo build --release
makensis installer/officego.nsi          # instalador en target/release/OfficeGo-setup.exe
```

```bash
./build.sh                             # junta src/*.ps1 y valida la sintaxis
pwsh test.ps1                          # 65 pruebas del motor
pwsh prueba-arranque.ps1               # que arranque por irm|iex y como archivo
pwsh prueba-interfaz.ps1 -Factor 1.15  # que ninguna pantalla se solape, con letra más ancha
```

La guía de la app está en [`app/LEEME.md`](app/LEEME.md). Una versión se publica subiendo la etiqueta `vX.Y.Z`: el CI lo comprueba todo en Windows y sube los archivos con [`CHANGELOG.md`](CHANGELOG.md) como notas. Las versiones siguen el [versionado semántico](https://semver.org/lang/es/) y todas las notas están en [Releases](../../releases).

## Créditos

| | | |
|---|---|---|
| <img src="https://github.com/xynitra.png" width="48"> | **[Xynitra](https://github.com/xynitra)** · @xynitra | desarrollo |
| <img src="https://github.com/MariaDSalazar.png" width="48"> | **[María del Carmen Salazar Torres](https://github.com/MariaDSalazar)** · @MariaDSalazar | colaboración |

Gracias a Microsoft por la [Office Deployment Tool](https://learn.microsoft.com/microsoft-365-apps/deploy/overview-office-deployment-tool), a [Slint](https://slint.dev) por la interfaz, a [MAS](https://github.com/massgravel/Microsoft-Activation-Scripts) y a la comunidad de [massgrave.dev](https://massgrave.dev), de donde salió la idea del catálogo de versiones. ¿Algo no funciona? [Abre un issue](../../issues/new) con una captura.

## Aviso

Proyecto independiente, sin relación con Microsoft ni respaldado por ella. Microsoft, Office y Windows son marcas de Microsoft Corporation. Cada quien es libre de usarlo como quiera. Licencia [MIT](LICENSE).
