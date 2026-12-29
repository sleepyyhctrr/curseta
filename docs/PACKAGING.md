# Paquetes locales de Punterola

Los guiones toman la versión de `Cargo.toml`, compilan la interfaz y la CLI desde un `git archive` de la revisión elegida y usan la carpeta `packs/` que se les pasa. La carpeta debe estar completa, con `index.json`, imágenes, archivos de cursores y `licenses/`. Los paquetes se generan sin firma.

## Windows x64

Desde la raíz, en PowerShell 7, con 7-Zip, Git y FedoraLinux-45 en WSL. Fedora necesita `rsync`, `~/.local/bin/cargo-ram` y el enlazador MinGW x64 y el destino Rust `x86_64-pc-windows-gnu`.

```powershell
./packaging/package-windows.ps1 -Packs ./packs -Output ./dist -Revision HEAD
```

El guion descarga NSIS 3.13 y verifica su SHA256. El instalador usa el idioma de Windows, crea un acceso directo en Inicio y deja marcada la opción de abrir Punterola al terminar. La instalación por usuario se registra en Aplicaciones instaladas. Para una prueba silenciosa, pasa `/S /D=C:\ruta\temporal` al instalador, con `/D=` al final. El ZIP se puede extraer en cualquier carpeta y abrir con `punterola-app.exe`.

## Linux x64

Desde la raíz, en Linux o Fedora WSL, con Docker y `rsync`. Sustituye `HEAD` por el commit que quieras empaquetar.

```bash
bash packaging/package-linux.sh ./packs ./dist HEAD
```

El contenedor construye sobre Debian 12 y el guion registra la versión mínima de glibc de ambos binarios en `GLIBC-linux-x64.txt`. Elige el `.deb` para Debian o Ubuntu y el `.rpm` para Fedora. Para AppImage, da permiso de ejecución y abre el archivo. El `.tar.gz` puede extraerse en una carpeta vacía y lanzarse desde `usr/bin/punterola-app`. AppImage y tar.gz usan las bibliotecas gráficas del escritorio. Los paquetes instalables declaran esas dependencias.

En Windows, `-SourceTree` acepta una copia ya extraída. En Linux, se puede pasar la ruta de esa copia como tercer argumento. Cada guion genera su propio archivo `SHA256SUMS-*.txt` en la carpeta de salida.
