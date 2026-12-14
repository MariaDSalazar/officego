<p align="center"><img src="app/assets/logo.svg" width="120" alt="OfficeGo logo"></p>

<h1 align="center">OfficeGo</h1>

<p align="center">Microsoft Office on Windows 10 and 11, straight from Microsoft and with what you choose</p>

<p align="center"><a href="README.md">Español</a> · <b>English</b></p>

<p align="center">
  <img src="assets/badges/rust.svg" height="28" alt="Rust 1.98">
  <img src="assets/badges/slint.svg" height="28" alt="Slint 1.19">
  <img src="assets/badges/windows.svg" height="28" alt="Windows 10 and 11">
  <img src="assets/badges/powershell.svg" height="28" alt="PowerShell 5.1">
  <img src="assets/badges/mit-en.svg" height="28" alt="MIT License">
</p>

<p align="center"><img src="capturas/escritorio/en/inicio.png" width="860" alt="Home with the installed Office (Word, Excel and PowerPoint, activated), Office 2024 as what fits this computer and the shortcuts to repair, enter a key and make an offline installer"></p>

OfficeGo checks your computer, tells you which Office version fits it and downloads it from Microsoft's servers with what you tick: only Word and Excel, the whole suite, or with Visio and Project. Then it activates it with your key, repairs it when something breaks and builds an offline installer for the other computers at home or in the classroom. It comes as a desktop app, native in Rust and Slint, in Spanish and English and updating itself, and as a PowerShell script that runs even on the oldest laptop.

<table align="center">
  <tr>
    <td align="center"><b>6</b><br><sub>Office versions</sub></td>
    <td align="center"><b>7</b><br><sub>install languages</sub></td>
    <td align="center"><b>~10 MB</b><br><sub>of memory</sub></td>
    <td align="center"><b>0</b><br><sub>accounts or telemetry</sub></td>
  </tr>
</table>

<p align="center">
  <a href="https://github.com/MariaDSalazar/officego/releases/latest/download/OfficeGo-setup.exe"><b>Download the app</b></a> ·
  <a href="https://github.com/MariaDSalazar/officego/releases/latest/download/OfficeGo.exe"><b>PowerShell version</b></a> ·
  <a href="#with-one-command"><b>With one command</b></a> ·
  <a href="https://officego.pages.dev"><b>Website (Spanish)</b></a>
</p>

## What's inside

| | |
|:--|:--|
| **Home** | Your Office with its apps, its version and whether it is activated, the version that fits your computer with a button to install it, and shortcuts to what is used most |
| **Install** | Three steps: the version, the apps, and a review of the exact `configuration.xml` before anything is asked of Microsoft |
| **Six versions** | Microsoft 365, 2024, 2021, 2019, 2016 and 2013, with their editions, in seven languages, 64 or 32-bit, plus Visio and Project as add-ons |
| **Real progress** | Percentage, speed and time left, with the progress on the taskbar button too; stop the download and it picks up where it was |
| **Activate** | The license status in words, with its type and the end of the key, and your 25-character product key |
| **Computer** | Windows, processor, memory, graphics and disks, with the recommendation on top and a report to copy |
| **Tools** | Repair, make an offline installer, see, save and open the `configuration.xml`, open the work folder and uninstall carefully |
| **Look** | Light, dark or the Windows theme, in Spanish or English, with keyboard shortcuts; the window opens where and as big as you left it |
| **Notices** | A Windows notification when an install ends with OfficeGo in the background |
| **Updates** | Shows what each new version brings and installs it on top with one button |
| **PowerShell version** | The same recommendation in a Windows Forms window, nothing to install, and an unattended mode for classrooms |

## Install and update

- Download [`OfficeGo-setup.exe`](https://github.com/MariaDSalazar/officego/releases/latest/download/OfficeGo-setup.exe) and open it. It installs for your user in `%LOCALAPPDATA%\OfficeGo`, without admin rights, with a Start menu shortcut (the desktop one is optional)

<p align="center"><img src="capturas/escritorio/instalador.png" width="480" alt="The OfficeGo installer welcome, with its indigo logo (in Spanish)"></p>

- The installer is not signed, so Windows warns the first time: **More info** → **Run anyway**
- Installing Office does need admin rights: if you opened OfficeGo without them, it offers **Restart with permissions**
- On start, OfficeGo asks GitHub whether there is a new version. If there is, a window shows what it brings: **Update now** downloads it, checks its SHA-256 and OfficeGo's signature, closes, installs on top and opens again; **Later** stops asking about that version
- **Settings** → **Check now** looks whenever you want, and **When to check** can leave it to you
- Nothing to install? [`OfficeGo-portable.exe`](https://github.com/MariaDSalazar/officego/releases/latest/download/OfficeGo-portable.exe) is the same app in one file, to carry on a USB stick; when there is a new version it takes you to its page

<p align="center"><img src="capturas/escritorio/en/actualizacion.png" width="860" alt="The new version window, with what it brings, What's new, Later and Update now"></p>

## Home

- **Your Office:** the apps you have, with their version, bits and language, and whether it is activated
- **What fits this computer:** the version that suits it under Microsoft's published requirements, with **Install** to go straight to it and **See all**
- Shortcuts to **Repair Office**, **Enter your key** and **Offline installer**
- Notices when something matters: little space, a 32-bit Windows, old graphics or missing permissions
- In the sidebar, a summary of the computer (Windows, memory, free space and permissions), with **Ask for permissions** if OfficeGo opened without them, and the new version when there is one

## Install

<p align="center"><img src="capturas/escritorio/en/version.png" width="860" alt="Step 1, Version: the six Office versions as cards, with Office 2024 marked for this computer"></p>

1. **Version:** the six versions as cards, with the one that suits your computer marked **For this computer**. Every card says how big it is and which Windows it needs, and the ones that do not run on your Windows are dimmed
2. **Apps:** the edition, the Office language and the architecture, and only the apps you tick. Changing the edition adjusts them: with Standard, Access turns off because that edition does not include it. Visio and Project come as add-ons in the same order, with what they add
3. **Review:** your choice in one sentence, how much is downloaded, a reminder to save what you have open in Word, Excel or PowerPoint, and the exact `configuration.xml` Microsoft will receive, with colors and buttons to copy it or save it to a file. **Install now** or **Download only**

<table>
  <tr>
    <td width="50%"><img src="capturas/escritorio/en/aplicaciones.png" alt="Step 2, Apps: edition, Office language, architecture, Word, Excel and PowerPoint ticked and the Visio and Project add-ons"></td>
    <td width="50%"><img src="capturas/escritorio/en/revisar.png" alt="Step 3, Review: the summary of Office 2024 Professional Plus and the colored configuration.xml"></td>
  </tr>
</table>

- While it installs, a ring with the percentage, the steps with their time, the speed and the time left. 2019, 2021, 2024 and 365 go in two stages: first everything is downloaded to `%TEMP%\OfficeGo`, measuring what is already on disk, then it installs from there
- **Stop** halts the download and **Resume** picks up where it was
- The OfficeGo taskbar button shows the same progress, and if the window is not in front when it ends, Windows lets you know

## Activate

<p align="center"><img src="capturas/escritorio/en/activar.png" width="860" alt="Activate with Office activated and the product key row"></p>

- The license status in words: whether it is activated, its type (volume, retail or Microsoft 365) and the last 5 characters of the key, with **Check** to look again
- Where to find your key: on the Office box or card, in the purchase email or in your Microsoft account
- **Product key:** typed with or without dashes. If Microsoft does not activate Office, OfficeGo tells you why with what it answered
- Office 2019, 2021 and 2024 installed with OfficeGo are volume editions: they do not take retail or store keys. Microsoft 365 is activated by signing in to Word

## Computer

<p align="center"><img src="capturas/escritorio/en/equipo.png" width="860" alt="Computer with Office 2024 recommended on top and the operating system, processor, memory and graphics cards"></p>

- On top, the version that fits your computer with its edition and **Install this**
- One card per part: operating system (build, architecture and PowerShell), processor (frequency, cores and threads and current use), memory (modules and how much is free), graphics (brand, resolution and acceleration) and every disk with its space
- **Refresh** (or <kbd>F5</kbd>) looks again and **Copy report** leaves it ready to paste when you ask for help

## Tools

<p align="center"><img src="capturas/escritorio/en/herramientas.png" width="860" alt="Tools: repair, make an offline installer, view the configuration.xml, open the working folder and uninstall"></p>

- **Repair the installation:** Microsoft's quick repair, with no download and without touching your documents or the license
- **Create an offline installer:** downloads the version chosen in Install to a folder with `setup.exe`, its `configuration.xml` and `instalar.cmd`. Copy the folder to another computer, open it and it installs without internet
- **See the configuration.xml** and **Open the work folder**, where Microsoft's installer and its logs stay
- **Open a configuration.xml:** loads the choices from a file, one saved with OfficeGo or your own, ready to review in Install. If the file asks for no Office version OfficeGo knows, it tells you
- **Uninstall:** removes Office but not your documents, and first asks you to type the word DELETE, so a stray click is not enough

## Help and Settings

<table>
  <tr>
    <td width="50%"><img src="capturas/escritorio/en/ayuda.png" alt="Help with the version, who makes it, the links and the common problems"></td>
    <td width="50%"><img src="capturas/escritorio/en/ajustes.png" alt="Settings with the theme, the language, updates and the keyboard shortcuts"></td>
  </tr>
</table>

- **Help:** the version, who makes it, the code and where to report a bug, answers to common problems and what it is built with
- **Settings:** the theme (Windows, light or dark, which the title bar icon also switches), the app language, when to look for new versions and the list of shortcuts

<table>
  <tr>
    <td width="50%"><img src="capturas/escritorio/inicio-claro.png" alt="Home in the light theme"></td>
    <td width="50%"><img src="capturas/escritorio/aplicaciones-claro.png" alt="The Apps step in the light theme"></td>
  </tr>
</table>

| Key | What it does |
|:--|:--|
| <kbd>Ctrl</kbd> + <kbd>1</kbd> to <kbd>7</kbd> | Go to each screen in the menu |
| <kbd>Ctrl</kbd> + <kbd>,</kbd> | Open settings |
| <kbd>F5</kbd> | Check the computer again |
| <kbd>Esc</kbd> | Close a notice window |

## PowerShell version

<p align="center"><img src="capturas/inicio.png" width="600" alt="The PowerShell version with the same recommendation in a Windows Forms window"></p>

The same recommendation and the same engine in a Windows Forms window (in Spanish), for old computers or where you cannot install programs. It activates with your key or with MAS, without opening its menu.

### With one command

Open **PowerShell as administrator** (<kbd>Windows</kbd> key, type `PowerShell`, *Run as administrator*) and paste:

```powershell
irm https://raw.githubusercontent.com/MariaDSalazar/officego/main/OfficeGo.ps1 | iex
```

If you did not open it as administrator, it notices, asks for permissions and opens again. It also comes as a file: [`OfficeGo.exe`](https://github.com/MariaDSalazar/officego/releases/latest/download/OfficeGo.exe), double-click and go.

<details><summary><b>Every option for installing without windows</b></summary>

```powershell
& ([scriptblock]::Create((irm https://raw.githubusercontent.com/MariaDSalazar/officego/main/OfficeGo.ps1))) -Instalar 2021 -Apps Word,Excel,PowerPoint -Silencioso -Activar
```

| Option | What it does |
|---|---|
| `-Instalar` | `365` `2024` `2021` `2019` `2016` `2013` |
| `-Edicion` | `ProPlus` (default), `Standard`, `Professional`, `HomeStudent`… |
| `-Apps` | `Word,Excel,PowerPoint`. Whatever is not named is not installed |
| `-Complementos` | `VisioPro`, `VisioStd`, `ProjectPro`, `ProjectStd` |
| `-Idioma` | `es-es` (default), `es-mx`, `en-us`, `pt-br`, `fr-fr`, `de-de`, `it-it` |
| `-Bits` | `64` or `32`. By default, Windows' own |
| `-Activar` | Activates when done. Without `-Instalar`, it only activates |
| `-Desinstalar` | Removes Office from the computer |
| `-Silencioso` | No Microsoft windows and no questions |
| `-Ayuda` | Shows all this in the console |

`irm | iex` cannot take options; that is why `[scriptblock]::Create` is used. `OfficeGo.exe` takes the same ones: `.\OfficeGo.exe -Instalar 2021 -Apps Word,Excel`.

</details>

## Which version fits

| Version | Needs |
|---|---|
| Office LTSC **2024** | Windows 11, or Windows 10 version 22H2 |
| Office LTSC **2021** | Windows 10 version 1809 or later |
| Office **2019** | Windows 10 |
| Office **2016** and **2013** | Windows 7 SP1 or later |

OfficeGo needs Windows 10 or 11, admin rights to install, 5 GB free on the system drive and internet (or an offline installer made beforehand).

| Microsoft route | For | Can apps be chosen? |
|---|---|---|
| **Office Deployment Tool** · `setup.exe /download` and `/configure` | Microsoft 365, 2024, 2021 and 2019 | Yes |
| **Click-to-Run** · `c2rsetup.officeapps.live.com` | 2016 and 2013 | No, it downloads the whole suite |

## Performance

Measured on this computer with 3.0:

- The window shows in under a second
- A single process using 8 to 12 MB of memory; 2.6, built with Tauri, opened seven processes that added up to about 200 MB
- The installer is 5.4 MB and the portable app 14.7 MB, with no WebView2 or other dependencies

## What it does not do

- It asks for no account and sends no usage statistics. The only thing leaving your computer, apart from Microsoft's downloads, is the GitHub check for a new version
- It downloads Office from nowhere but Microsoft's servers, and Microsoft's own tool installs it
- It installs, activates, repairs or uninstalls nothing until you confirm
- It does not run on Windows 7 or 8, even though Office 2016 and 2013 support them

## Build

You need Rust 1.98 with the MSVC toolchain. The interface is Slint 1.19, drawn on the processor; the Office logic lives in `src/*.ps1`, the same for the app and the PowerShell version, and the app runs it with Windows PowerShell 5.1.

```bash
cd app
cargo run
cargo test -- --include-ignored          # 22 tests, one against the real engine
cargo build --release
makensis installer/officego.nsi          # installer in target/release/OfficeGo-setup.exe
```

The app's guide is in [`app/LEEME.md`](app/LEEME.md) (Spanish). A version is published by pushing the `vX.Y.Z` tag: CI checks everything on Windows and uploads the files with [`CHANGELOG.md`](CHANGELOG.md) as notes. All the notes are in [Releases](../../releases).

## Credits

| | | |
|---|---|---|
| <img src="https://github.com/xynitra.png" width="48"> | **[Xynitra](https://github.com/xynitra)** · @xynitra | development |
| <img src="https://github.com/MariaDSalazar.png" width="48"> | **[María del Carmen Salazar Torres](https://github.com/MariaDSalazar)** · @MariaDSalazar | collaboration |

Thanks to Microsoft for the [Office Deployment Tool](https://learn.microsoft.com/microsoft-365-apps/deploy/overview-office-deployment-tool), to [Slint](https://slint.dev) for the interface, and to [MAS](https://github.com/massgravel/Microsoft-Activation-Scripts) and the [massgrave.dev](https://massgrave.dev) community, where the idea for the version catalog came from. Something not working? [Open an issue](../../issues/new) with a screenshot.

## Notice

An independent project, not affiliated with or endorsed by Microsoft. Microsoft, Office and Windows are trademarks of Microsoft Corporation. Everyone is free to use it as they wish. [MIT](LICENSE) License.
