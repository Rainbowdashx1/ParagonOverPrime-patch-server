# Selección de transporte inicial frente a AES de sesión

## Conclusión

Para el flujo implementado en `server/src/overprime.rs`, **el servidor debe responder a `login` con AES de sesión**, aunque la petición `login` recibida use XOR+Snappy inicial.

La razón es el orden de la conexión, no el valor de `Protocol` ni el transporte de entrada:

1. El códec recién creado es XOR+Snappy (`mode = 1`, vtable `0x144bec330`).
2. `welcome` se decodifica con ese códec inicial.
3. Si el contenido descifrado tiene `type == "Rijndael"`, el cliente instala un códec AES (`mode = 2`, vtable `0x144bec348`) con `key` e `iv` recibidos.
4. Desde ese punto, el despachador usa únicamente el virtual `+8` del códec instalado para recibir, y el virtual `+0x10` del mismo códec para enviar.
5. El servidor Rust escribe `welcome` antes de entrar en el bucle de recepción. Por tanto, la respuesta login se escribe detrás de `welcome` en el mismo flujo. El cliente procesa primero `welcome`, cambia a AES y después espera AES para la respuesta login.

No se desprende ninguna corrección de la selección de salida actual: `server/src/overprime.rs:138` ya usa `encode_session_frame`. La decodificación dual de entrada permite tanto un login enviado antes de procesar `welcome` (inicial) como uno enviado después (AES); esos dos casos no son contradictorios.

## Dos niveles de objeto que no deben confundirse

En `0x141a61cf0`, `param_1` es el manager de socket. Hay dos objetos distintos con un campo en offset `0x30`:

| Nivel | Campo | Función |
|---|---|---|
| manager | `manager+0x30` | Puntero al wrapper criptográfico. |
| wrapper | `wrapper+0x28` | Puntero al códec actual; este puntero cambia de inicial a AES. |
| wrapper | `wrapper+0x30` | Byte puesto a cero en el constructor y a uno durante el manejo de `welcome`. |
| códec | `codec+0x08` | Etiqueta de modo: 1 inicial, 2 AES de sesión. |

El virtual `+8` de `0x141a61e3b` se invoca sobre `*(manager+0x30)+0x28`, es decir, sobre el códec, no sobre el manager ni directamente sobre el wrapper.

## Creación y estado inicial

### Creación del wrapper guardado en `manager+0x30`

En `0x141a5e2c0`:

- `0x141a5e337`: comprueba el byte `manager+0x401b8`.
- `0x141a5e33e`: si es cero, salta a `0x141a5e358` y no crea otro wrapper.
- `0x141a5e340`: si es distinto de cero, limpia ese byte.
- `0x141a5e34f`: llama a la factoría `0x141a41f40`.
- `0x141a5e354`: guarda `RAX` en `manager+0x30`.

`0x141a41f40` usa `0x141b1cb40` y la factoría `0x141f7c930`; el valor retornado por ésta llega en `RAX` a la escritura de `0x141a5e354`.

### Constructor que inicializa el layout criptográfico

La entrada `.pdata` es `0x141a429d0–0x141a42a3f`. Su cuerpo muestra:

- `0x141a429e3`: instala el vtable del wrapper `0x144bec378`.
- `0x141a429ed`: pone `wrapper+0x28 = 0`.
- `0x141a429f5`: pone `wrapper+0x30 = 0` como byte.
- `0x141a429f9–0x141a429fe`: reserva `0x10` bytes para el códec inicial.
- `0x141a42a0d`: instala el vtable inicial `0x144bec330`.
- `0x141a42a17`: escribe modo `1` en `codec+0x08`.
- `0x141a42a22`: guarda el códec en `wrapper+0x28`.

La única referencia al vtable inicial encontrada en el ejecutable es `0x141a42a0d`; véase `vtable-and-welcome-references.tsv`.

## Vtables y operaciones

Datos exportados en `crypto-vtables.tsv`:

| Vtable | Offset | Destino | Operación demostrada |
|---|---:|---:|---|
| `0x144bec330` | `+0x00` | `0x14082a620` | Destructor del códec inicial. |
| `0x144bec330` | `+0x08` | `0x141a4ad50` | Decodificación inicial. |
| `0x144bec330` | `+0x10` | `0x141a4d1e0` | Codificación inicial. |
| `0x144bec348` | `+0x00` | `0x141a44c40` | Destructor AES; libera key/iv. |
| `0x144bec348` | `+0x08` | `0x141a4b2d0` | Descifrado AES de sesión. |
| `0x144bec348` | `+0x10` | `0x141a4d9c0` | Cifrado AES de sesión y delimitador. |
| `0x144bec360` | `+0x08` | `0x141a4add0` | Descifrado con clave estática para `welcome`. |
| `0x144bec360` | `+0x10` | `0x141a4d360` | Cifrado con clave estática para `welcome`. |
| `0x144bec378` | `+0x00` | `0x141a44bf0` | Destructor del wrapper. |

El códec inicial no es AES con otra clave:

- `0x141a4ad50` copia la entrada y llama a `0x141a4b4f0`.
- `0x141a4b4f0` aplica XOR con semilla `longitud % 40`, incrementa la máscara con esa semilla, descomprime mediante `0x141a7f1e0` y restaura el delimitador escapado.
- `0x141a4d1e0` llama a `0x141a4dd90`; éste escapa el delimitador, comprime mediante `0x141a7ead0`, aplica el mismo XOR y añade `@z#6*#4$`.

## Manejador `welcome` y cambio de estado

### Selección del manejador

En `0x141a79fc0`:

- `0x141a7a015`: carga `0x144bed568`, cadena `welcome`.
- `0x141a7a01c`: compara el protocolo.
- `0x141a7a021–0x141a7a023`: si la comparación no es igual, `JNZ 0x141a7a0b5` abandona la rama welcome.
- Si es igual, el flujo llega a `0x141a7a087`: carga `manager+0x30` en `RCX`.
- `0x141a7a08b`: llama a `0x141a6e6e0(wrapper, json)`.

### Instalación de AES

En `0x141a6e6e0`:

- `0x141a6e8c7`: `0x141a4add0` descifra `param` con la clave estática de welcome.
- `0x141a6e913`: pone a uno el byte `wrapper+0x30`.
- `0x141a6e99e`: carga `Rijndael`.
- `0x141a6e9a8`: compara `type` con `Rijndael`.
- `0x141a6e9ad–0x141a6e9af`: si no coincide, `JNZ 0x141a6eb5e` omite la creación e instalación del códec AES.
- `0x141a6ea0f` y `0x141a6ea80`: leen `key` e `iv`.
- `0x141a6ea95–0x141a6ea9a`: reserva `0x30` bytes.
- `0x141a6eaab`: instala `0x144bec348`.
- `0x141a6eacd`: escribe modo `2`.
- `0x141a6eb16` y `0x141a6eb23`: copian key/iv al nuevo objeto.
- `0x141a6eb28`: conserva el códec antiguo.
- `0x141a6eb2c`: sustituye `wrapper+0x28` por el AES.
- `0x141a6eb35–0x141a6eb3d`: destruye el códec antiguo mediante su virtual `+0`.

Por tanto, el virtual `+8` **cambia**: empieza siendo `0x141a4ad50` y pasa a `0x141a4b2d0` sólo tras la rama válida de welcome. No es siempre AES.

## Recepción: no hay fallback ni selección por mensaje

En `0x141a61cf0`:

- `0x141a61d1b–0x141a61d1f`: si `manager+0x30 == 0`, retorna.
- `0x141a65540` separa tramas por `@z#6*#4$` y las entrega en orden.
- `0x141a61e28`: carga `manager+0x30`.
- `0x141a61e2c`: carga `wrapper+0x28`.
- `0x141a61e30`: obtiene su vtable.
- `0x141a61e3b`: `CALL qword ptr [RAX+0x08]`.
- Sólo después de decodificar comprueba longitud, construye JSON y examina `ack` o despacha el protocolo.

No hay una prueba AES seguida de una prueba inicial en este despachador. Tampoco hay una rama que decida el códec mirando `login`, `heartbeat` o `ack`. El campo `ack` interviene después de la decodificación para correlacionar callbacks.

## Envío: login y heartbeat comparten el estado

### Login

`0x141a2d2a0` construye el protocolo `login` y en `0x141a2de17` llama a `0x141a716b0`.

En `0x141a716b0`:

- `0x141a717b5`: carga `manager+0x30`.
- `0x141a717bc`: si es nulo, salta al error `0x141a719fc`.
- `0x141a71818`: si existe, llama a `0x141a4d2b0`.

### Heartbeat

`0x141a76360` construye `heartbeat` y en `0x141a763e0` llama a `0x141a71cf0`.

En `0x141a71cf0`:

- `0x141a71ea2`: carga `manager+0x30`.
- `0x141a71eb1`: llama al mismo `0x141a4d2b0`.

La rama temporal de heartbeat (`0x141a763a9`) sólo decide si toca emitirlo; no escoge transporte.

### Codificador común

En `0x141a4d2b0`:

- `0x141a4d2d1`: carga `wrapper+0x28`.
- `0x141a4d31b`: carga el vtable.
- `0x141a4d329`: `CALL qword ptr [RAX+0x10]`.

Así, login y heartbeat salen inicial antes del cambio y AES después. El byte `wrapper+0x30` y las etiquetas de modo no se consultan en estas rutas para escoger una rama; la selección efectiva es el puntero de vtable del códec instalado.

## Reset y destrucción

`0x141a489c0` cierra el socket si existe y en `0x141a489eb` pone `manager+0x30 = 0`. Esta función no llama al destructor del wrapper.

El destructor del wrapper, `0x141a44bf0`, está en el vtable `0x144bec378`; destruye el códec de `wrapper+0x28`, ejecuta la destrucción base y, si corresponde, libera `0x38` bytes. El destructor AES `0x141a44c40` libera las asignaciones de key e iv.

Queda sin determinar el momento exacto en que la factoría/gestión de objetos invoca el destructor después de que el manager pierda la referencia.

## Correspondencia con el servidor Rust

- `welcome_frame` termina en `encode_initial_frame` (`server/src/overprime.rs:47–60`).
- `serve_connection` escribe welcome en `server/src/overprime.rs:87–89`, antes del bucle de lectura de `:93`.
- La entrada intenta AES y luego inicial en `:115–128`.
- Toda respuesta se codifica con `encode_session_frame` en `:138`.

Regla que se desprende del cliente: **welcome inicial; después de procesar un welcome Rijndael válido, tramas siguientes AES**. Para el servidor actual, eso significa responder login con AES tanto si la petición fue inicial como si fue AES.

No se modificó `overprime.rs`, porque su selección de salida ya coincide con esa regla.

## Indeterminado

- El enlace entre la factoría `0x141a41f40` y el constructor `0x141a429d0` pasa por el sistema de clases/factoría (`0x141b1cb40`, `0x141f7c930`); no hay un `CALL` directo a `0x141a429d0` en las referencias exportadas. La identificación estructural es fuerte: es la única referencia al vtable inicial y también instala el vtable y campos exactos del wrapper. No se resolvió el registro interno de la clase.
- El momento de destrucción final del wrapper tras `manager+0x30 = 0` no se determinó.
- Los logs antiguos no pueden clasificarse individualmente sin sus bytes y su orden de welcome/login. El código permite login inicial o AES según el instante de envío, por lo que no se asumió que fueran iguales.
- En el manejador examinado no hay una alternativa a `Rijndael`. Si `type` no coincide, se omite la instalación AES; no se infirió ningún otro algoritmo.

## Artefactos

- `pdata-entries.tsv`: entradas `.pdata` usadas para recuperar cuerpos ausentes del listado.
- `vtable-and-welcome-references.tsv`: referencias a vtables, welcome y llamada al manejador.
- `constructor-lifecycle-references.tsv`: referencias de creación, reset y codificadores comunes.
- `crypto-vtables.tsv`: punteros crudos de los vtables.
- `strings.tsv`: cadenas decodificadas por Ghidra.
- `decompiled-pdata/`: constructor, factoría y receptor recuperados mediante `.pdata`, con C e instrucciones.
- `decompiled/`, `decompiled-followup/`, `decompiled-core/`: decompilaciones de apoyo.
- `instructions/`: desensamblados dirigidos de cada rama citada.
- `scripts/ExportPdataEntries.java`: localiza entradas `.pdata` sin autoanálisis.
- `scripts/DecompilePdataFunctions.java`: desensambla sólo las entradas `.pdata` pedidas y exporta C e instrucciones.

## Verificación

Todas las ejecuciones exitosas usaron este prefijo:

```bash
JAVA_HOME='C:\Program Files\Android\openjdk\jdk-21.0.13.1' \
  /c/Users/Pablo/ghidra_12.2_PUBLIC/support/analyzeHeadless.bat \
  /c/Users/Pablo/overprime-revival/ghidra/scan-project OverprimeScan \
  -process ParagonClient-Win64-Shipping.exe -noanalysis -readOnly
```

Se ejecutaron, mediante `-scriptPath` y `-postScript`:

1. `ScanAddressReferences` y `DecompileAtAddresses` para vtables, welcome, recepción y envío.
2. `ExportPdataEntries` para fijar los límites de función.
3. `DecompilePdataFunctions ... 141a42a0d 141a41f40 141a5e4ad`; las tres entradas terminaron con estado `ok` y Ghidra informó `Discarding changes ... read-only file`.
4. `ReadPointersAt`, `DecodeStringsAt`, `ExportInstructions` y las decompilaciones de apoyo; `decompiled-core/summary.tsv` tiene estado `ok` en las diez funciones exportadas.

El intento previo por dirección interior dejó dos `function_not_found` en `decompiled-followup/summary.tsv`; esos dos cuerpos se recuperaron después mediante `.pdata` y sus resultados finales tienen estado `ok` en `decompiled-pdata/summary.tsv`.

No se ejecutó el juego ni el servidor, no se descargó contenido y no se modificó cliente, servidor ni base de datos Ghidra.
