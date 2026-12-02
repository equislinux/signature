# Seguridad

## Modelo de confianza

Una firma válida demuestra que el poseedor de una clave privada firmó el payload
exacto. No demuestra quién es el poseedor. La confianza viene de comparar la
clave pública por un canal separado y confiable.

- `signature verify ARCHIVO --key trusted.pub` fija la clave pública esperada.
- Sin `--key`, se usa la clave pública incrustada en la firma y se muestra un
  aviso. Esto solo comprueba consistencia interna.
- El key ID y el fingerprint ayudan a comparar claves, pero un atacante puede
  generar claves con IDs arbitrarios. Compara siempre el fingerprint completo o
  usa un archivo de clave de confianza.

## Qué garantizan las firmas

- Con una clave pública fijada: los bytes del payload coinciden con lo que firmó
  esa clave.
- La firma cubre bytes crudos, no una representación parseada.
- El bloque interno se valida con CRC, magia, versión, algoritmo, hash y key ID
  antes de la comprobación Ed25519.
- Los envoltorios separados se parsean de forma estricta: cabecera exacta, sin
  campos duplicados o desconocidos y tamaño limitado.

## Qué no garantizan las firmas

- Confidencialidad. Las firmas no cifran el contenido.
- Anonimato, negación o negación plausible.
- Tiempo confiable. No hay timestamp ni log de transparencia.
- Revocación. Un key ID no es un mecanismo de revocación.
- Protección contra una máquina comprometida, keylogger, firmante malicioso o
  robo de la clave privada.
- Indetectabilidad. El bloque interno es visible y se añade al archivo.
- Supervivencia a reescrituras del formato. Editores, optimizadores, servicios de
  subida y conversores pueden eliminar o corromper el bloque.

## Manejo de la clave privada

- El seed Ed25519 de 32 bytes se cifra con `age` y una contraseña antes de
  escribirse.
- En Unix, los archivos de clave privada se escriben con modo 0600.
- El seed se borra de memoria (zeroize) tras construir la clave y cifrarla.
  `SigningKey` se compila con la feature `zeroize`.
- La contraseña se lee de la terminal con `rpassword`; no se acepta como
  argumento de línea de comandos ni variable de entorno.
- Haz copia de seguridad de la clave privada y de la contraseña por separado.
  Perder cualquiera de las dos impide firmar.
- Usa una contraseña fuerte y única. `age` usa scrypt, pero un atacante offline
  todavía puede probar contraseñas débiles.

## Firmas incrustadas

- El modo `sign` por defecto añade un trailer visible de 124 bytes a una copia
  del archivo.
- El archivo original no se modifica y la copia firmada preserva los bits de
  modo Unix.
- Añadir un trailer puede romper formatos estrictos. Usa `--mode detached`
  cuando el consumidor rechace datos al final.
- `sign` rechaza un archivo que ya contiene una firma incrustada.
- Añadir datos después de la firma la oculta de `verify`; es una denegación de
  verificación, no una falsificación.
- Eliminar el bloque también es una denegación de verificación. No puede crear
  una firma válida para bytes modificados.

## Firmas separadas

- El archivo `.sig` es texto y se puede inspeccionar.
- Contiene la clave pública, pero eso no es un ancla de confianza.
- Otra firma válida sobre el mismo contenido puede reemplazar el sidecar, así que
  fija la clave esperada.
- Usa el modo separado para formatos estrictos, artefactos de release y flujos
  donde un sidecar sea aceptable.

## Mensajes

Los mensajes son independientes de las firmas:

- Se cifran con `age` y una contraseña, aportando confidencialidad e integridad
  del cifrado.
- No autentican al remitente. Usa una firma si importa la autenticidad.
- El CRC del contenedor detecta corrupción accidental, no reemplazo malicioso.
- El trailer genérico `PMG1` puede romper formatos estrictos y es detectable.
- Mantén una contraseña separada para mensajes; no reutilices la contraseña de la
  clave de firma.

## Amenazas y mitigaciones

| Amenaza | Efecto | Mitigación |
| --- | --- | --- |
| Payload modificado | La verificación falla | Ed25519 sobre digest BLAKE3 |
| Bloque de firma modificado | Falla la verificación o el parseo | CRC y validación estricta del bloque |
| Clave pública reemplazada | Se verifica la firma del atacante | Fijar con `--key` |
| Key ID alterado | Error de parseo | Recalcular el key ID desde la clave pública |
| Firma eliminada | No se encuentra firma | Conservar una copia confiable; sidecar o firma incrustada |
| Datos añadidos al final | La firma incrustada queda oculta | Verificar el archivo exacto; no añadir datos |
| Contraseña débil | Recuperación offline de la clave | Contraseña fuerte y única |
| Clave privada filtrada | Falsificación | Permisos, copias de seguridad y hardware para alto valor |
| Parser estricto rechaza el trailer | Archivo inutilizable en esa herramienta | Usar modo separado |
| Editor reescribe el archivo | Firma perdida | Conservar los bytes firmados; verificar antes de usar |
| Adversario cuántico | Falsificación de firmas Ed25519 | Aún no hay PQC; planificar firmas híbridas |

## Buenas prácticas

1. Genera una clave separada por propósito o proyecto.
2. Guarda las claves privadas y las contraseñas de forma segura.
3. Fija las claves públicas con `--key` en scripts y flujos de verificación.
4. Verifica el fingerprint por un canal externo antes de confiar en una clave
   nueva.
5. Usa firmas separadas para JSON, archivos comprimidos, contenedores multimedia
   y otros formatos estrictos.
6. Conserva el archivo original y la copia firmada.
7. Verifica la copia firmada, no el original, cuando uses el modo incrustado.
8. No añadas datos a un archivo firmado.
9. No uses mensajes como sustituto de firmas.
10. Mantén las dependencias actualizadas y ejecuta `cargo audit` o comprobaciones
    equivalentes al construir releases.

## Limitaciones conocidas

- Sin trust store ni descubrimiento de claves.
- Sin revocación, expiración ni metadatos de rotación.
- Sin timestamps ni log de transparencia.
- Sin firmas post-cuánticas.
- Sin interoperabilidad minisign, OpenSSH, OpenPGP, JWS o COSE.
- Sin chunks de firma nativos por formato todavía.
- Sin modo esteganográfico todavía.
- Sin protección contra un host de firma comprometido.
