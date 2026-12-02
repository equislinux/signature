# Instalación

## Requisitos

- Rust 1.88 o superior con Cargo. La edición 2024 necesita 1.85 y el conjunto
  de dependencias fijado incluye crates que requieren 1.88. El desarrollo usa
  Rust 1.100.
- Acceso a la red hacia crates.io para la primera compilación, salvo que las
  dependencias ya estén en caché.
- Se recomienda un compilador de C para dependencias optimizadas; el proyecto no
  requiere bibliotecas del sistema en tiempo de ejecución.
- Una terminal interactiva para las contraseñas. Pasar la contraseña por stdin no
  funciona con `rpassword`.

## Compilar desde el código fuente

```bash
git clone https://github.com/equislinux/signature.git
cd signature
cargo build --release --locked
./target/release/signature --version
```

El binario queda en `target/release/signature`.

## Instalar con Cargo

Desde la raíz del repositorio:

```bash
cargo install --path . --locked
```

Cargo instala el binario en el directorio de binarios de Cargo, normalmente
`~/.cargo/bin/signature`. Asegúrate de que ese directorio esté en `PATH`.

Verifica la instalación:

```bash
signature --version
signature --help
```

La versión debe ser `signature 0.1.0`.

## Actualizar

Desde un checkout actualizado:

```bash
git pull
cargo install --path . --locked --force
```

`--force` reemplaza el binario instalado.

## Desinstalar

```bash
cargo uninstall signature
```

Si compilaste sin instalar, elimina el directorio `target/` o el binario que
hayas copiado a otro sitio.

## Comprobaciones de desarrollo

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --locked
cargo build --locked
```

Si `Cargo.lock` cambió después de añadir dependencias, ejecuta `cargo test` una
vez y luego `cargo test --locked` para confirmar que el lockfile es consistente.

## Notas por plataforma

- Linux es la plataforma probada.
- macOS y otros sistemas tipo Unix deberían funcionar; allí se aplican los modos
  de archivo Unix (claves privadas 0600 y preservación del bit ejecutable en las
  copias firmadas).
- Windows debería compilar, pero no se aplican los bits de modo Unix y el
  comportamiento de las contraseñas depende de la consola. La herramienta no
  gestiona ACLs de Windows.

## Solución de problemas

### `signature: command not found`

Añade el directorio de binarios de Cargo a `PATH`:

```bash
export PATH="$HOME/.cargo/bin:$PATH"
```

Añade esa línea al perfil de tu shell si hace falta.

### Rust es demasiado antiguo

Actualiza el toolchain:

```bash
rustup update stable
rustc --version
```

### Falla `--locked`

El lockfile puede estar desactualizado tras un cambio de dependencias. Ejecuta
`cargo test` sin `--locked` y confirma después con `cargo test --locked`.

### La contraseña falla con `No such device or address`

El prompt de contraseña requiere una terminal interactiva. Ejecuta el comando
directamente en lugar de pasar la entrada por una tubería:

```bash
signature keygen
signature sign documento.pdf
```

### Ya existen archivos de clave

`keygen` se niega a sobrescribir claves existentes. Usa otro nombre o directorio:

```bash
signature keygen --name trabajo --output-dir ~/.config/signature
```

### Un formato estricto deja de abrirse después de firmar

El modo incrustado por defecto añade un trailer. Usa el modo separado:

```bash
signature sign documento.pdf --mode detached
signature verify documento.pdf --key signature.pub
```
