<div align="center">

<img src="docs/brand/banner.png" alt="Eclipze: la música brilla más en la oscuridad" width="100%">

<br>

**Reproductor de YouTube Music nativo, ligero y de código abierto.**<br>
Para Windows, Linux y macOS. La app de Android vive en la rama [`android`](../../tree/android).

[![Descargar](https://img.shields.io/github/v/release/Iampro1712/Eclipze_Player?filter=v*&label=descargar&color=E05CC8&labelColor=1A0F22&style=for-the-badge)](../../releases)
[![Licencia](https://img.shields.io/badge/licencia-GPL--3.0-B98CFF?labelColor=1A0F22&style=for-the-badge)](LICENSE)
[![Rust](https://img.shields.io/badge/hecho%20con-Rust%20%2B%20egui-FF5C8A?labelColor=1A0F22&style=for-the-badge)](https://github.com/emilk/egui)

</div>

> [!IMPORTANT]
> Eclipze no está afiliado, respaldado ni relacionado de ninguna forma con YouTube ni con Google.

## Qué tiene

- **Todo YouTube Music**: tu inicio, explorar, búsqueda, artistas, álbumes y tu biblioteca.
- **Letras sincronizadas** que siguen la canción, incluso en idiomas que no sabes leer.
- **Escuchar juntos**: la misma canción, en el mismo segundo, desde casas distintas.
- **Trae tu biblioteca de Spotify** en unos clics.
- **Descargas sin conexión** y subida de tus propios archivos.
- **Volumen uniforme** entre canciones y saltos rápidos.
- **Temas de la comunidad** reconstruidos de forma nativa, fondo animado y desenfoque real.
- **Se actualiza sola** y se siente parte de tu escritorio.
- **Sin Chromium**: un único ejecutable de unos 20 MB que empieza a sonar antes de terminar de descargar.

## Descargar

Descarga el instalador o la versión portable desde [Releases](../../releases).

## Compilar desde el código

### Windows

Hay que instalar dos cosas, una sola vez:

1. **Visual Studio Build Tools** con la carga de trabajo **"Desarrollo para el escritorio con C++"** (incluye el compilador MSVC y el SDK de Windows):
   ```powershell
   winget install Microsoft.VisualStudio.2022.BuildTools --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
   ```
2. **Rust** (rustup), con la versión estable más reciente:
   ```powershell
   winget install Rustlang.Rustup
   rustup update stable
   ```

Opcional: **Git** (`winget install Git.Git`) para clonar, **NASM** (`winget install NASM.NASM`) para que el decodificador de video compile más rápido, e **Inno Setup** (`winget install JRSoftware.InnoSetup`) solo si quieres generar el instalador.

Después, en una terminal nueva:

```powershell
git clone https://github.com/Iampro1712/Eclipze_Player.git
cd Eclipze_Player
cargo build --release
```

La primera compilación tarda varios minutos. El ejecutable queda en `target\release\eclipze.exe` y se puede abrir directamente.

Para generar el instalador (`installer\Output\eclipze-setup-<versión>.exe`):

```powershell
& "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe" installer\eclipze.iss
```

Linux y macOS: ver las instrucciones del [README original de ytm-rs](https://github.com/grapedjuice/ytm-rs#building-from-source).

### Actualizaciones dentro de la app

La app busca versiones nuevas en los releases de este repo. Solo cuenta los tags `vX.Y.Z` (los `android-v…` se ignoran). Para que la app se actualice sola, el release tiene que llevar los archivos con el nombre que espera, por ejemplo `eclipze-setup-0.4.0.exe` para la versión instalada y `eclipze-portable-0.4.0.zip` para la portable.

## Licencia y créditos

Eclipze es software libre bajo la [GPL-3.0](LICENSE).

- Basado en [ytm-rs](https://github.com/grapedjuice/ytm-rs), de [grapedjuice](https://github.com/grapedjuice). Gracias por el trabajo que hace posible este reproductor.
- Letras, temas y fondo: Better Lyrics API y su tienda de temas, Kawarp (MIT © Better Lyrics).
- Fuentes e iconos: Inter, DM Sans, Google Sans Flex, Figtree, Instrument Sans (SIL OFL 1.1), Lucide (ISC).

<div align="center"><br><img src="docs/brand/logo.svg" width="56" alt=""><br><sub>La música brilla más en la oscuridad.</sub></div>
