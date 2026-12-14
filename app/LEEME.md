# OfficeGo · versión de escritorio

La misma herramienta que la versión 1.x, con una interfaz nativa en Slint y Rust: un
solo proceso, sin navegador por dentro.
**El motor no se duplica:** Rust deja en `%TEMP%\OfficeGo-motor` los mismos
`src/*.ps1` que usa la 1.x (los toma con `include_str!` de la raíz del repositorio) y
los invoca a través de un puente. Un arreglo en `src/2-motor.ps1` vale para las dos.

## Cómo está montado

| Ruta | Qué lleva |
|---|---|
| `motor-api.ps1` | El puente: recibe la petición en la variable `OFFICEGO_PAYLOAD` (JSON, sin líos de comillas) y responde en UTF-8 con los nombres que espera Rust. Consultas: una línea `{"data":…}` o `{"error":…}`. Tareas: una línea por evento y al final `done` o `failed`. Lo vacío no se envía: en PowerShell 5.1 un `$(if …)` sin salida sale en el JSON como `{}` y no como `null`. Instalar por el ODT va en dos tiempos, `/download` a una carpeta con el avance medido en el disco y `/configure` desde ella. |
| `src/engine.rs` | Escribe el motor una vez por ejecución, llama a Windows PowerShell por su ruta completa y tipa cada respuesta. Una tarea siempre termina: si PowerShell muere a mitad, devuelve `engineStopped` con el final de su error, y si la línea final no encaja, `engineAnswer` con lo que llegó. `stop` corta la tarea en curso con todo lo que abrió y la da por `stopped`. |
| `src/model.rs`, `src/errors.rs` | Los tipos que responde el motor y `AppError`, cuyos códigos se pintan como `errors:<código>`. |
| `src/updates.rs` | La última release de GitHub con las viñetas de sus notas, la descarga del instalador, su comprobación con el SHA-256 que publica GitHub y el arranque del instalador encima con `/P /UPDATE /R`. |
| `src/app.rs` | El controlador: el estado de la interfaz, lo que hace cada botón y lo que se le pasa a Slint. |
| `src/selection.rs` | Las reglas de la selección (qué apps trae cada edición, complementos por versión), las mismas que `Ajustar-Seleccion` en la 1.x. |
| `src/i18n.rs` | Los textos de `locales/` con números, listas y plurales según el idioma (ICU). |
| `src/system.rs` | Lo de Windows: el progreso en el botón de la barra de tareas y el aviso cuando una tarea termina con OfficeGo en segundo plano. |
| `src/settings.rs` | Tema, idioma, buscar actualizaciones y la versión pospuesta, en `%APPDATA%\OfficeGo\settings.json`. |
| `ui/*.slint` | Las siete pantallas, la barra lateral, el diálogo (`Modal`) y la ventana de actualización. `state.slint` es todo lo que Rust y Slint se pasan. |
| `locales/<idioma>/<espacio>.json` | Todo el texto que se ve. Español es la base; inglés va igual. |
| `design/tokens.json` | Colores, espacios, letra, bordes y tamaños. `build.rs` los convierte en el global `Theme` de Slint. |
| `installer/firmar.sh`, `installer/firma-officego.pub` | La firma de las actualizaciones: la clave privada Ed25519 vive fuera del repositorio (`~/.officego/firma-officego.pem`) y la pública va dentro de la app. La app solo ofrece una versión cuando su instalador trae `OfficeGo-setup.exe.sig` y la firma del SHA-256 coincide. |
| `installer/officego.nsi` | El instalador por usuario: la misma carpeta, la misma entrada de «Agregar o quitar programas» y los mismos parámetros `/P /UPDATE /R` que el de la 2.x, para que la 2.6 se actualice encima. Toma la versión del propio `officego.exe`. |

## Cómo se amplía

- **Texto nuevo:** la clave en todos los idiomas de `locales/` (la prueba `every_language_speaks_the_base_keys` falla si falta en uno). La lógica devuelve claves o códigos; las pantallas pintan `I18n.t(clave)`.
- **Idioma nuevo:** una carpeta más en `locales/` con los mismos archivos. Sin tocar código.
- **Código nuevo del motor** (un motivo, un paso, un error): la variante en Rust y su texto en `locales/`.
- **Acción nueva:** el caso en `motor-api.ps1` y la variante en `Query` o `Task` de `engine.rs` (la prueba `the_bridge_answers_every_action` comprueba que el puente la atiende).
- **Color o tamaño nuevo:** en `design/tokens.json`, y `Theme.grupo-nombre` en Slint.

## Reglas

- La lógica de Office vive en `src/*.ps1` de la raíz. Rust y Slint no deciden nada sobre versiones, ediciones ni requisitos: lo preguntan.
- El código va en inglés y sin comentarios, salvo docstrings de una línea para lo que el código no puede decir. Los textos, en `locales/`.
- Nada de colores ni tamaños sueltos en los componentes: todo sale de los tokens. Los iconos, de Lucide.
- Ninguna tarea arranca sin que el usuario la confirme. Desinstalar pide escribir la palabra.

## Comandos

```powershell
cargo run
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo test -- --ignored                  # el motor de verdad, en este Windows
cargo build --release
makensis installer/officego.nsi          # instalador en target/release/OfficeGo-setup.exe
```

## Publicar una versión

Versionado semántico: PATCH solo arregla, MINOR añade funciones, MAJOR cambia algo que
el usuario tiene que saber.

1. Subir `version` en `Cargo.toml` (la app, el instalador y la pantalla Ayuda la leen de ahí) y, si cambió la 1.x, `$script:VERSION` en `src/0-parametros.ps1` de la raíz y `./build.sh`.
2. Reemplazar `CHANGELOG.md` de la raíz con lo cambiado desde la última versión, una viñeta `- ` por cambio: son las notas del release, y la ventana de actualización de quien tenga la versión anterior las muestra tal cual.
3. En un Windows 10 u 11 de escritorio, `cargo test -- --ignored`: corre el motor de verdad, que el CI no prueba porque su runner es un Windows Server virtual.
4. Commit, push y `git tag v3.1.0 && git push origin v3.1.0`. El CI solo corre con la etiqueta: nada se compila en cada push.
5. Cuando el CI publique la release, firmar el instalador desde el equipo que guarda la clave: `bash app/installer/firmar.sh v3.1.0`. Sube `OfficeGo-setup.exe.sig`, y hasta entonces las copias instaladas no ofrecen la versión nueva.

`.github/workflows/compilar.yml` comprueba que la etiqueta coincide con la versión,
corre todas las comprobaciones de las dos versiones y publica `OfficeGo.exe`,
`OfficeGo.ps1`, `OfficeGo.cmd`, `OfficeGo-setup.exe` y `OfficeGo-portable.exe`. La app
instalada busca en la última release el archivo que acaba en `-setup.exe`, lo baja,
comprueba su SHA-256 y se instala encima con `/P /UPDATE /R`; la portable abre la
página de la release.
