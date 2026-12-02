# Formatos

Esta página describe los formatos en disco que produce y consume `signature`
0.1.0. Los formatos están versionados; las versiones desconocidas se rechazan.

## Resumen

| Objeto | Contenedor | Tamaño |
| --- | --- | --- |
| Clave privada | Cabecera de texto más cifrado age en hex | Pequeño, limitado a 64 KiB |
| Clave pública | Cabecera de texto más clave de 32 bytes en hex | 89 bytes con salto de línea |
| Firma separada | Envoltorio de texto | Unos 300 bytes, limitado a 4 KiB |
| Firma incrustada | Bloque de 111 bytes más footer de 13 bytes | 124 bytes |
| Mensaje PNG | Chunk privado `pmSG` | Cifrado más 12 bytes de overhead |
| Mensaje genérico | Cifrado más footer `PMG1` | Cifrado más 17 bytes |

## Algoritmos y separación de dominio

- Algoritmo de firma: Ed25519 (RFC 8032).
- Hash de contenido: BLAKE3.
- Key ID: primeros 8 bytes de BLAKE3(clave pública).
- Fingerprint: BLAKE3 completo de la clave pública, en hex.
- Separador de dominio separado: `signature/v1/file\0`.
- Separador de dominio interno: `signature/v1/internal\0`.

El separador de dominio se antepone al digest de 32 bytes antes de firmar. Los
dos modos no se pueden confundir entre sí.

## Archivos de clave

Archivo de clave privada:

```text
signature-private-key-v1
<cifrado age del seed Ed25519 de 32 bytes, en hex>
```

El cifrado lo produce `age` con una identidad scrypt basada en contraseña. En
Unix el archivo se escribe con modo 0600.

Archivo de clave pública:

```text
signature-public-key-v1
<64 caracteres hex: la clave pública de 32 bytes>
```

Ambos archivos se parsean de forma estricta: cabecera exacta, una línea de
payload, ninguna línea extra no vacía y un límite de 64 KiB.

## Envoltorio de firma separada

Formato de texto:

```text
signature-v1
algorithm ed25519
hash blake3
key-id <16 caracteres hex>
public-key <64 caracteres hex>
signature <128 caracteres hex>
```

- `key-id` debe ser igual a BLAKE3(public-key)[0..8].
- Se rechazan campos desconocidos o duplicados, algoritmos desconocidos y hashes
  desconocidos.
- El archivo se lee con un límite de 4 KiB.
- El mensaje firmado es `signature/v1/file\0 || BLAKE3(archivo)`.
- El envoltorio cubre solo el contenido; los metadatos no se firman.

## Bloque de firma incrustada

El modo `sign` por defecto escribe:

```text
bytes del payload
bloque SGB1 (111 bytes)
footer SGF1 (13 bytes)
```

El payload son todos los bytes anteriores al bloque. El bloque y el footer quedan
excluidos del payload firmado.

### Estructura del bloque

| Offset | Longitud | Campo |
| --- | --- | --- |
| 0 | 4 | Magia `SGB1` |
| 4 | 1 | Versión, actualmente 1 |
| 5 | 1 | Algoritmo, 1 = Ed25519 |
| 6 | 1 | Hash, 1 = BLAKE3 |
| 7 | 8 | Key ID |
| 15 | 32 | Clave pública |
| 47 | 64 | Firma Ed25519 |
| 111 | | Fin del bloque |

### Estructura del footer

| Offset | Longitud | Campo |
| --- | --- | --- |
| 0 | 4 | Magia `SGF1` |
| 4 | 1 | Versión, actualmente 1 |
| 5 | 4 | Longitud del bloque, big-endian, debe ser 111 |
| 9 | 4 | CRC32 del bloque, big-endian |
| 13 | | Fin del footer |

Overhead total: 124 bytes.

### Verificación

1. Leer los últimos 13 bytes.
2. Si no empiezan por `SGF1`, informar de que no existe firma incrustada.
3. Validar la versión del footer y la longitud del bloque.
4. Leer el bloque de 111 bytes y verificar su CRC32.
5. Decodificar el bloque; validar magia, versión, algoritmo, hash y key ID.
6. Hashear con BLAKE3 los bytes del payload anteriores al bloque.
7. Verificar Ed25519 sobre `signature/v1/internal\0 || digest`.

Un footer o bloque malformado es un error, no un fallback. Añadir datos después
del footer oculta la firma a `verify`. `sign` rechaza un archivo que ya tiene una
firma incrustada.

### Compatibilidad

El trailer es universal pero no conoce el formato. Los parsers estrictos pueden
rechazar un archivo con bytes al final. Usa `--mode detached` para esos archivos.
Los contenedores de firma nativos por formato (chunk PNG, APPn de JPEG,
actualización incremental de PDF, comentario ZIP, comentarios de texto) están
planificados.

## Contenedores de mensajes

Los mensajes se cifran con `age` y una contraseña. Son independientes de las
firmas y no establecen quién los creó.

### Chunk de mensaje PNG

Los PNG usan un chunk ancillary privado:

- Tipo de chunk: `pmSG`.
- Posición: antes de `IEND`.
- Payload: cifrado age.
- CRC del chunk: CRC estándar de PNG sobre tipo y datos.
- Cifrado máximo: 64 KiB más el overhead de age.
- Se rechaza un archivo que ya tiene un bloque `pmSG` o datos al final.

### Trailer de mensaje genérico

Los archivos que no son PNG añaden:

```text
cifrado
PMG1 (4 bytes)
versión u8 (1)
longitud del cifrado u64, big-endian (8)
CRC32 del cifrado, big-endian (4)
```

El footer ocupa 17 bytes. La verificación lo lee desde el final, valida la
versión, comprueba los límites de la longitud, extrae el cifrado y verifica el
CRC. Un archivo sin la magia `PMG1` devuelve "no hay mensaje". Una magia
coincidente con versión, longitud o CRC inválidos es un error. Incrustar rechaza
un archivo que ya contiene un mensaje.

Los formatos estrictos pueden rechazar el trailer. El comando avisa para salidas
que no son PNG.

## Política de soporte de formatos

- `src/formats/<formato>/` es el lugar de los handlers nativos por formato. Hoy
  solo existe el de PNG.
- Las firmas internas usan actualmente el trailer genérico `SGB1`/`SGF1` para
  todos los archivos. Todavía no hay contenedores nativos de firma.
- Los mensajes usan el chunk `pmSG` para PNG y el trailer genérico `PMG1` para
  cualquier otro formato.
- El trailer genérico es el fallback. Funciona con bytes arbitrarios, pero puede
  romper consumidores estrictos como parsers JSON, algunas herramientas ZIP y
  contenedores multimedia.
- Al añadir un handler de formato, define el límite del payload y mantén el
  trailer genérico como fallback o rechaza la operación cuando no exista un
  contenedor seguro. No asumas que todo formato se puede modificar sin riesgo.
- Para firmas en formatos estrictos, usa `--mode detached`.

## Límites

| Elemento | Límite |
| --- | --- |
| Envoltorio separado | 4 KiB |
| Archivo de clave | 64 KiB |
| Entrada de firma separada/interna | Sin límite fijo, streaming |
| Mensaje | 64 KiB |
| Entrada de contenedor de mensaje | 64 MiB, en memoria |
| Overhead de firma incrustada | 124 bytes |
| Overhead de chunk de mensaje PNG | 12 bytes más el cifrado |
| Overhead de trailer de mensaje genérico | 17 bytes más el cifrado |

## Interoperabilidad

Los formatos actuales son específicos de `signature` 0.1.0. Todavía no hay
importación ni exportación para minisign, OpenSSH `sshsig`, OpenPGP, JWS o COSE.
La primitiva de firma es Ed25519 estándar, pero el envoltorio y el bloque interno
son propios.
