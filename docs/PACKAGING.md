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

## GitHub Actions

`.github/workflows/packages.yml` fabrica y prueba todos los paquetes. Se lanza a mano o al subir una etiqueta `v*`, que debe coincidir con la versión de `Cargo.toml`. No publica nada: si todo sale en verde, el artefacto `punterola-packages` contiene los seis paquetes, `GLIBC-linux-x64.txt` y un único `SHA256SUMS`. Los demás artefactos son intermedios.

Los packs se generan una vez con `scripts/packs.py` y se comparten entre los trabajos. Los programas de Windows se compilan en un contenedor de Fedora 45 (`Dockerfile.windows`), porque los enlazados con el MinGW de Ubuntu 24.04 se cierran al arrancar. Después se empaquetan con `package-windows.ps1 -Binaries CARPETA`, que no usa WSL.

Las pruebas también sirven en local. La del instalador (`-Kind setup`) se niega a ejecutarse fuera de GitHub Actions, porque instala en la cuenta actual.

```bash
bash packaging/test-linux.sh ./packs ./dist debian:12-slim deb
```

```powershell
./packaging/test-windows.ps1 -Packs ./packs -Dist ./dist -Kind portable
```

`PUNTEROLA_WORK` cambia la carpeta de trabajo de la compilación, que por defecto es `/dev/shm`.
