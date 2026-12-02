# Desarrollo

## Requisitos

- Rust 1.88 o superior (edición 2024 más el conjunto de dependencias fijado).
- Cargo.
- Opcional: un compilador de C para dependencias optimizadas.

## Compilar y probar

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --locked
cargo build --locked
cargo build --release --locked
```

La suite cubre generación de claves, carga de claves, cifrado, firmas separadas,
bloques de firma internos, parseo de PNG y trailers de mensajes. Las pruebas usan
directorios temporales y no tocan el repositorio.

## Estructura del proyecto

| Ruta | Responsabilidad |
| --- | --- |
| `src/main.rs` | Entrada clap y mapeo de códigos de salida. |
| `src/cli/args.rs` | Árbol de comandos, opciones y `SignMode`. |
| `src/cli/dispatch.rs` | Despacho de comandos y rutas de salida por defecto. |
| `src/commands/keygen.rs` | Prompts y salida de generación de claves. |
| `src/commands/sign.rs` | Firma interna y separada. |
| `src/commands/verify.rs` | Autodetección y verificación. |
| `src/commands/embed.rs` | Incrustación de mensajes. |
| `src/commands/extract.rs` | Extracción de mensajes. |
| `src/commands/mod.rs` | Rutas de salida por defecto. |
| `src/signatures/detached/` | `envelope.rs`, `payload.rs`, `sign.rs`, `verify.rs`, tests. |
| `src/signatures/internal/` | `block.rs`, `payload.rs`, `sign.rs`, `verify.rs`, tests. |
| `src/signatures/embedded/` | Placeholder del modo esteganográfico. |
| `src/keys/` | `file.rs` (formatos/carga), `generate.rs`, `identity.rs`, tests. |
| `src/messages/` | Despacho de contenedores y trailer `PMG1`. |
| `src/formats/png/` | Parser PNG, chunk `pmSG`, handlers de comandos, tests. |
| `src/prompt.rs` | Prompts de contraseña. |
| `src/limits.rs` | Límites compartidos de mensajes y contenedores. |
| `src/encryption.rs` | Cifrado age con contraseña. |
| `src/io_util.rs` | Lecturas limitadas, BLAKE3 en streaming, escrituras atómicas. |

La librería se llama `signature_app` porque `ed25519-dalek` depende de un crate
llamado `signature`. El binario y el paquete se llaman `signature`.

## Flujo de datos

### Firmar

```text
ARCHIVO -> BLAKE3 en streaming -> dominio || digest -> Ed25519
        -> interno: copia ARCHIVO + bloque SGB1 + footer SGF1
        -> separado: envoltorio de texto en ARCHIVO.sig
```

### Verificar

```text
ARCHIVO -> ¿footer/bloque incrustado? -> hashear payload -> verify_strict Ed25519
        -> si no -> ARCHIVO.sig -> parsear envoltorio -> hashear ARCHIVO -> verificar
```

### Mensajes

```text
ARCHIVO + TEXTO/ARCHIVO -> cifrar age -> chunk pmSG PNG o trailer PMG1 -> salida
```

## Convenciones

- Firma bytes crudos. No hashees texto parseado ni píxeles decodificados salvo
  que un contrato de formato versionado defina la canonicalización.
- Usa un separador de dominio distinto y versionado por modo.
- Procesa entradas grandes en streaming. `io_util::hash_file` y
  `write_new_with` evitan cargar el archivo completo.
- Usa `persist_noclobber` para salidas. Los comandos no deben sobrescribir
  archivos.
- Limita las entradas de los parsers y rechaza versiones desconocidas,
  longitudes, CRCs, duplicados y bloques malformados.
- Usa `verify_strict` para Ed25519.
- Borra secretos de memoria. No registres claves ni contraseñas.
- Evita comentarios en el código salvo que sean necesarios; el estilo del
  proyecto es código autoexplicativo y documentación en `docs/`.

## Añadir un modo de firma

1. Añade un módulo bajo `src/signatures/` con un formato fijo y versionado.
2. Elige un separador de dominio nuevo; nunca reutilices `file` o `internal`.
3. Define con precisión el límite del payload: qué bytes se firman y cuáles se
   excluyen.
4. Añade parseo estricto, comprobación de límites, CRC o validación equivalente y
   validación del key ID.
5. Rechaza firmas duplicadas y bloques corruptos.
6. Añade tests unitarios de round-trip, manipulación, claves incorrectas,
   truncamiento y datos malformados.
7. Conecta el modo en `SignMode`, `commands/sign.rs` y `commands/verify.rs`.
8. Actualiza `README.md`, `CHANGELOG.md` y la documentación en ambos idiomas.

## Añadir un handler de formato

- Mantén el trailer genérico como fallback para formatos sin contenedor seguro.
- Para un contenedor nativo, define cómo se reconstruye el payload tras eliminar
  el contenedor.
- Prueba con el consumidor real: visor de imágenes, lector de PDF, herramienta
  ZIP, shell, compilador o intérprete.
- Documenta si la firma sobrevive a las operaciones habituales de reescritura.
- Rechaza o avisa cuando el formato rechace datos al final.

## Versionado

- La versión del paquete es 0.1.0.
- Los formatos en disco usan bytes de versión y valores mágicos explícitos.
- Un cambio incompatible de formato necesita una versión nueva y una ruta de
  migración.
- No reinterpretes silenciosamente un bloque o envoltorio existente.
- Actualiza `CHANGELOG.md` y los dos directorios de documentación cuando cambie
  el comportamiento.

## Documentación

- Inglés: `docs/en/`.
- Español: `docs/es/`.
- Mantén los ejemplos ejecutables y coherentes con `--help`.
- Actualiza `docs/README.md` si cambia la estructura de archivos.

## Build de release

```bash
cargo build --release --locked
```

El binario de release es `target/release/signature`. Esta versión no incluye
paquete, instalador, completions de shell ni página man.

## Licencia

GPL-3.0-only. Consulta `LICENSE`.
