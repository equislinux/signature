# signature

`signature` es una herramienta local de línea de comandos para incrustar firmas
Ed25519 dentro de archivos. También admite firmas separadas `.sig` y mensajes
cifrados con contraseña como funciones secundarias.

- Versión: 0.1.0
- Licencia: GPL-3.0-only
- Repositorio: <https://github.com/equislinux/signature>
- Documentación en inglés: [../en/README.md](../en/README.md)

## Inicio rápido

```bash
cargo install --path . --locked
signature keygen
signature sign documento.pdf
signature verify documento.pdf.signed --key signature.pub
```

`sign` crea `documento.pdf.signed` por defecto y no modifica el archivo original.
La firma queda incrustada en la copia nueva.

## Documentación

- [Instalación](installation.md): requisitos, compilación, instalación y
  actualización.
- [Uso](usage.md): todos los comandos, opciones, flujos y códigos de salida.
- [Formatos](formats.md): claves, envoltorios de firma, bloques internos y
  contenedores de mensajes.
- [Seguridad](security.md): modelo de confianza, garantías, limitaciones y buenas
  prácticas.
- [Desarrollo](development.md): estructura del proyecto, pruebas, comandos de
  revisión y cómo ampliar la herramienta.

## Capacidades actuales

| Función | Estado |
| --- | --- |
| Generación de claves Ed25519 | Implementado |
| Firmas incrustadas en cualquier archivo | Implementado, trailer binario |
| Firmas separadas `.sig` | Implementado |
| Verificar firma incrustada | Implementado, autodetectado |
| Verificar firma separada | Implementado, explícita o por defecto |
| Mensajes cifrados con contraseña en cualquier archivo | Implementado, secundario |
| Chunk de mensajes PNG | Implementado, legado y comandos de mensajes |
| Chunks de firma por formato (PNG/JPEG/PDF/ZIP) | Planificado |
| Firmas esteganográficas | Planificado |
| Interoperabilidad minisign/OpenSSH/OpenPGP | Planificado |
| Timestamps, logs de transparencia, revocación | No implementado |
| Firmas post-cuánticas | No implementado |

## Diseño en un párrafo

La herramienta firma los bytes crudos de un archivo con Ed25519 sobre un digest
BLAKE3. El modo `sign` por defecto añade un bloque binario pequeño y un footer a
una copia del archivo, de modo que la firma viaja con el archivo sin necesidad de
un archivo lateral. Los bytes originales son el payload firmado; el bloque y el
footer quedan excluidos. La verificación lee el footer, valida el bloque, hashea
solo el payload original y comprueba la firma. El modo separado guarda la firma
en un archivo de texto aparte. Los mensajes son una función distinta que cifra
datos con `age` y una contraseña y los incrusta en un chunk PNG o en un trailer
genérico.
