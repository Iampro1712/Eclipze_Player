# Historial de cambios

Todos los cambios importantes de Eclipze para escritorio se anotan aquí. El formato
sigue [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/) y las versiones siguen
[Versionado Semántico](https://semver.org/lang/es/).

Esta lista también se incluye dentro de la app: es lo que se ve en **Ajustes › Novedades**
y en el aviso que aparece después de actualizar, y la sección de cada versión es la
descripción de su release en GitHub.

<!--
Cómo usarlo:
- Mientras trabajas, apunta cada cambio en "Sin publicar", en la categoría que toque:
  Añadido, Cambiado, Corregido, Eliminado u Obsoleto.
- Al publicar: cambia "[Sin publicar]" por "[X.Y.Z] - AAAA-MM-DD" (la misma versión de
  Cargo.toml), deja un "[Sin publicar]" vacío arriba y crea la etiqueta vX.Y.Z.
- Escribe para quien usa la app, no para quien la programa. La primera frase de cada
  punto es lo que sale en el aviso de "Actualizado".
-->

## [Sin publicar]

### Añadido
- **Historial de cambios en la app:** en Ajustes › Novedades puedes leer qué trajo cada versión, también sin conexión.

### Cambiado
- Las notas de cada versión salen de este historial, dentro de la app, en vez de descargarse de GitHub.

## [0.5.0-beta] - 2026-12-03

Beta de prueba, sobre todo para probarla en Mac. No se instala sola con el actualizador: hay que descargarla de la página de releases.

### Añadido
- **Nuevo diseño Liquid Glass** en el tema Eclipze (el predeterminado): barra lateral de vidrio flotante y el reproductor como una cápsula de vidrio centrada.
- **Now Playing independiente:** debajo de la portada tiene su propia barra de progreso, controles, volumen, me gusta, letras y cola. La barra de abajo se esconde mientras está abierto.
- **Animaciones:** la portada sale de la miniatura de la barra al abrir y vuelve al cerrar, se desliza al cambiar de canción y se encoge un poco en pausa.

### Corregido
- **macOS:** el icono del Dock respeta la cuadrícula de Apple y ya no se ve más grande que los demás.
- **macOS:** ya no aparece una línea de 1 px arriba de la ventana.
- **macOS:** el botón de letras cierra Now Playing en vez de quedar tapado por él.

### Eliminado
- Los temas "Apple Music" y "Apple Music Refine". El nuevo diseño Liquid Glass los sustituye.

## [0.4.0] - 2026-12-02

Primera versión pública de Eclipze para escritorio: un reproductor nativo de YouTube Music, rápido y ligero, para Windows, Linux y macOS. Basado en [ytm-rs](https://github.com/grapedjuice/ytm-rs) de grapedjuice (GPL-3.0).

### Añadido
- **Todo YouTube Music:** inicio, explorar, búsqueda, artistas, álbumes y tu biblioteca.
- **Letras sincronizadas** que siguen la canción.
- **Escuchar juntos:** la misma canción, en el mismo segundo, desde casas distintas.
- **Trae tu biblioteca de Spotify** en unos clics.
- **Descargas sin conexión** y subida de tus propios archivos.
- **Volumen uniforme** entre canciones.
- **Temas** con fondo animado y desenfoque real.
- **Actualizaciones automáticas** desde la propia app.
- **Instaladores** para Windows (instalador y portable, x64 y ARM64), macOS (Apple silicon e Intel) y Linux (.deb, AppImage, .tar.gz y Arch), con el nombre y el icono de Eclipze.

[Sin publicar]: https://github.com/Iampro1712/Eclipze_Player/compare/v0.5.0-beta...HEAD
[0.5.0-beta]: https://github.com/Iampro1712/Eclipze_Player/compare/v0.4.0...v0.5.0-beta
[0.4.0]: https://github.com/Iampro1712/Eclipze_Player/releases/tag/v0.4.0
