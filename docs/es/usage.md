# Uso

## Conceptos

- **Claves**: `keygen` crea un par Ed25519. La clave privada se cifra con una
  contraseña; la pública se puede compartir.
- **Firmas**: cubren los bytes crudos de un archivo. El tipo de archivo no
  importa: texto, código, binarios, imágenes, archivos comprimidos o cualquier
  otro.
- **Firma incrustada**: el modo `sign` por defecto añade un bloque pequeño a una
  copia nueva del archivo.
- **Firma separada**: `--mode detached` escribe la firma en un archivo `.sig`
  aparte.
- **Mensajes**: función secundaria que cifra datos con contraseña y los incrusta
  en un archivo. Los mensajes no son firmas.

## Resumen de comandos

```text
signature keygen [--name NOMBRE] [--output-dir DIR]
signature sign ARCHIVO [--key CLAVE] [--mode internal|detached] [--output RUTA]
signature verify ARCHIVO [--signature SIG] [--key PUB]
signature message embed ARCHIVO (--message TEXTO | --message-file RUTA) --output SALIDA
signature message extract ARCHIVO
signature message png inspect ARCHIVO
signature message png embed IMAGEN MENSAJE SALIDA
signature message png extract IMAGEN
```

Usa `signature --help` y `signature <comando> --help` para la lista completa de
opciones.

## Claves

### Generar un par de claves

```bash
signature keygen
```

Crea, en el directorio actual:

- `signature.key`: clave privada cifrada con `age` y una contraseña.
- `signature.pub`: clave pública.

El comando pide la contraseña dos veces y rechaza contraseñas vacías o distintas.
Nunca sobrescribe archivos de clave existentes.

Elige otro nombre o directorio:

```bash
signature keygen --name trabajo --output-dir ~/.config/signature
```

`--output-dir` debe existir. `--name` no puede contener separadores de ruta.

La salida incluye:

- **Key ID**: primeros 8 bytes de BLAKE3(clave pública), 16 caracteres hex.
- **Fingerprint**: BLAKE3 completo de la clave pública, 64 caracteres hex.

El key ID es una ayuda de búsqueda, no una garantía de seguridad.

### Archivos de clave privada

El material privado se cifra antes de escribirse. En Unix el modo del archivo es
0600. Haz copia de seguridad de la clave privada y de su contraseña; perder
cualquiera de las dos impide firmar. Nunca compartas `signature.key`.

## Firmar

### Modo incrustado (por defecto)

```bash
signature sign documento.pdf
```

Crea `documento.pdf.signed`. El `documento.pdf` original no se modifica. La copia
nueva contiene los bytes originales seguidos de un bloque de firma y un footer de
124 bytes. La firma cubre solo los bytes originales.

Elige otra salida:

```bash
signature sign documento.pdf --output firmados/documento.pdf
```

La ruta de salida no debe existir. El comando se niega a sobrescribir archivos.

Usa este modo para:

- archivos de texto y código;
- ejecutables y scripts (en Unix se preservan los bits de modo en la copia);
- PNG, PDF y otros archivos cuando la herramienta receptora tolere datos al
  final.

Si el archivo ya contiene una firma incrustada, `sign` se niega. Firma una copia
nueva o usa el modo separado.

### Modo separado

```bash
signature sign documento.pdf --mode detached
```

Crea `documento.pdf.sig`, un archivo de firma de texto. El original no se
modifica. Usa este modo para formatos estrictos que rechazan bytes al final, o
cuando quieras mantener la firma aparte.

La clave privada por defecto es `signature.key` en el directorio actual. Usa
`--key` para elegir otra:

```bash
signature sign documento.pdf --key ~/.config/signature/trabajo.key
```

## Verificar

### Autodetección

```bash
signature verify documento.pdf.signed
```

`verify` busca primero un bloque de firma incrustado al final del archivo. Si lo
encuentra, verifica el payload. Si no, busca `ARCHIVO.sig` junto al archivo y
verifica esa firma separada.

Si todo va bien, imprime:

```text
Signature valid (embedded).
Key ID:      <16 caracteres hex>
Fingerprint: <64 caracteres hex>
```

o `Signature valid (detached).` para una firma separada.

### Fijar una clave pública de confianza

```bash
signature verify documento.pdf.signed --key signature.pub
```

Si la firma la hizo otra clave, la verificación falla. Sin `--key`, se usa la
clave pública incrustada en la firma y se muestra un aviso. Una clave incrustada
demuestra consistencia interna, no la identidad del firmante.

### Forzar una firma separada

```bash
signature verify documento.pdf --signature firmas/documento.pdf.sig --key signature.pub
```

`--signature` desactiva la autodetección de firmas incrustadas.

### Códigos de salida

| Código | Significado |
| --- | --- |
| 0 | El comando terminó y la firma es válida. |
| 1 | Error de ejecución, archivo ausente, firma inválida o clave incorrecta. |
| 2 | Uso inválido de la línea de comandos (gestionado por clap). |

## Mensajes (secundario)

Los mensajes cifran datos con `age` y una contraseña. No autentican al remitente.
Usa firmas cuando necesites autenticidad.

### Incrustar un mensaje

Texto en línea:

```bash
signature message embed notas.txt --message "texto confidencial" --output notas.msg
```

Mensaje desde un archivo:

```bash
signature message embed notas.txt --message-file mensaje.txt --output notas.msg
```

- `--message` y `--message-file` son mutuamente excluyentes y se requiere
  exactamente uno.
- `--output` es obligatorio.
- La salida no debe existir.
- La entrada no debe contener ya un mensaje.
- El comando pide la contraseña dos veces.
- El mensaje está limitado a 64 KiB; el contenedor a 64 MiB.

Los PNG usan el chunk privado `pmSG`. Los demás archivos añaden un trailer
`PMG1`. El comando avisa para salidas que no son PNG porque los formatos
estrictos pueden rechazar datos al final.

### Extraer un mensaje

```bash
signature message extract notas.msg
```

Los bytes descifrados se escriben en la salida estándar sin añadir un salto de
línea. El comando pide la contraseña. Detecta PNG por su firma y usa el chunk
`pmSG`; los demás archivos usan el trailer `PMG1`.

### Comandos PNG heredados

```bash
signature message png inspect imagen.png
signature message png embed imagen.png mensaje.txt con-mensaje.png
signature message png extract con-mensaje.png
```

- `inspect` muestra dimensiones, datos al final y si hay un bloque `pmSG`.
- `embed` es solo para PNG y lee el mensaje de un archivo.
- `extract` es solo para PNG.

Estos comandos se mantienen por compatibilidad. Para trabajo nuevo, prefiere
`message embed` y `message extract`.

## Flujos habituales

### Firmar y verificar un script

```bash
signature keygen
signature sign deploy.sh
signature verify deploy.sh.signed --key signature.pub
```

El bit ejecutable se conserva en la copia firmada. Ejecuta la copia firmada solo
después de verificarla.

### Firmar un formato estricto

```bash
signature sign config.json --mode detached
signature verify config.json --key signature.pub
```

Usa el modo separado para JSON, algunos consumidores de ZIP, contenedores
multimedia o cualquier herramienta que rechace bytes al final.

### Firmar un PDF

```bash
signature sign informe.pdf
signature verify informe.pdf.signed --key signature.pub
```

Los lectores de PDF suelen tolerar datos al final, pero algunos optimizadores o
servicios de subida reescriben el archivo. Conserva el original y la copia
firmada.

### Mensaje en un PNG

```bash
signature message embed foto.png --message "nota" --output foto.msg.png
signature message png inspect foto.msg.png
signature message extract foto.msg.png
```

### Mensaje en cualquier archivo

```bash
signature message embed notas.txt --message-file mensaje.txt --output notas.msg
signature message extract notas.msg
```

Puede que la salida no abra en parsers estrictos por el trailer añadido.

### Verificar con clave fijada

```bash
signature verify documento.pdf.signed --key trusted.pub
```

Úsalo en scripts y comprobaciones de releases. Sin la clave fijada se muestra un
aviso y el código de salida sigue indicando que la firma es válida respecto a la
clave incrustada.

## Comportamiento y límites

- Firmar y verificar procesan el archivo en streaming; no hay límite fijo de
  tamaño.
- Las firmas incrustadas añaden 124 bytes a la copia de salida.
- Los comandos de mensajes leen hasta 64 MiB en memoria y aceptan mensajes de
  hasta 64 KiB.
- Las salidas se crean de forma atómica y nunca sobrescriben rutas existentes.
- Las firmas incrustadas solo se detectan al final del archivo. Si se añaden
  datos después de la firma, `verify` deja de verla.
- La herramienta no implementa trust store, revocación, timestamps ni logs de
  transparencia.
