# Serialización exacta de la cookie UDP stateless

Fuente analizada: `ParagonClient-Win64-Shipping.exe.original` (MD5 importado por Ghidra: `591134083e0ff1b5e5b60be2ba1a0fe2`). Todas las direcciones son las del ejecutable original. Las conclusiones proceden de descompilación puntual mediante `.pdata`, sin usar autoanálisis global como evidencia.

## Resultado

Sea `S` la cadena visible devuelta por el virtual `+0x78` con argumento `1`, y `L` su longitud en caracteres sin contar el NUL. La cookie calcula:

```text
N = L + 1

preimage =
    little_endian_u64(bit_pattern_ieee754(timestamp_f64))  // 8 bytes
  || little_endian_i32(N)                                  // 4 bytes; N > 0
  || ascii_bytes(S)                                        // L bytes
  || 00                                                    // un solo NUL

key = *(state + ((selector == 0) ? 0x30 : 0x40))         // puntero a 64 bytes
cookie = HMAC_SHA1(key[64 bytes], preimage)                  // 20 bytes
```

La longitud del preimage es `12 + N = 13 + L` bytes. Expresada en bits es `8 * (13 + L)`. El cuarto argumento de `0x141d67550` es la longitud **en bytes**, no en bits. La salida HMAC usada es completa: 20 bytes = 160 bits.

No hay padding adicional del bit-writer, longitud UTF-16 negativa, segundo NUL ni selector de clave dentro del preimage.

## Cadena exacta de dirección

La vtable real del objeto es `0x144f83230`. Su entrada `+0x78`, almacenada en `0x144f832a8`, es `0x1421efb10`. La constructora `0x1421e9090` instala esa vtable y las fábricas del subsistema crean ese mismo objeto.

El virtual `0x1421efb10` hace lo siguiente:

```text
numeric_host = getnameinfo(sockaddr, sockaddr_len,
                           host_buffer, 0x401,
                           NULL, 0, NI_NUMERICHOST /* 2 */)

if protocol == IPv6:
    numeric_host = numeric_host antes del primer "%" y de todo el scope
    base = "[" + numeric_host + "]"       // porque el argumento es 1
else:
    base = numeric_host                    // IPv4, sin corchetes

port = virtual_0x30() = ntohs(sockaddr.sin_port)
S = base + ":" + decimal_sin_relleno(port)
```

Por tanto, IPv4 produce `IP:puerto`; IPv6 produce `[IP]:puerto`, sin `%scope`. La conversión binario a texto de la IP la ejecuta `WS2_32!getnameinfo`; el ejecutable no contiene otro algoritmo de canonicalización IPv6.

La llamada de cookie fija el tercer argumento a `1`, así que el puerto siempre está incluido en esta ruta.

## Evidencia

### Vtable, construcción y puerto

- `address-vtable.tsv:2-17`: vtable `0x144f83230`; `+0x30 = 0x1421ec8a0` y `+0x78 = 0x1421efb10`.
- `decompiled-proof/1421e9090.c:15-17`: la constructora escribe `0x144f83230` en el objeto; `:68-77` selecciona familia `0x17` (IPv6) o `2` (IPv4).
- `decompiled-address-construction/1421e9cd0.c:12-28` y `decompiled-address-construction/1421e9d60.c:12-28`: ambas fábricas llaman a esa constructora y devuelven el objeto compartido.
- `socket-subsystem-vtable.tsv:18-20`: las fábricas están en la vtable del subsistema de sockets; la fábrica sin argumentos es virtual `+0x90`.
- `decompiled-address/1421ec8a0.c:16-30`: el virtual `+0x30` devuelve `ntohs` del campo de puerto en `objeto + 10`.
- `decompiled-proof/14378f390.c:69` y `cookie-hmac-disassembly.tsv:45-49`: llamada al virtual `+0x78` con `R8B = 1`.

### Formato IPv4/IPv6

- `address-and-flags-disassembly.tsv:23-30`: `getnameinfo` recibe buffer `0x401`, servicio NULL y flags `2`.
- `decompiled-proof/1421efb10.c:73-117`: ruta no IPv6; copia el host ANSI con longitud `L + 1`, incluido el NUL.
- `decompiled-proof/1421efb10.c:162-218`: construye el delimitador `%`, lo busca y elimina desde ese punto hasta el final.
- `decompiled-proof/1421efb10.c:219-243`: elige `[%s]` cuando el argumento es `1`, o `%s` cuando es `0`.
- `decompiled-proof/1421efb10.c:256-265`: formatea `:%d` y anexa `Num - 1` caracteres, excluyendo el NUL temporal del sufijo.
- `address-format-strings.tsv:2-8`: cadenas literales `%`, `:%d`, `[%s]` y `%s`.

### FString en el preimage

- `decompiled-codec/141c418e0.c:40-55`: ruta de escritura; con el flag `0x40` a cero, recorre los UTF-16 y exige que todos sean `<= 0x7f` para la ruta ANSI. IP, corchetes, dos puntos y puerto cumplen ese chequeo.
- `decompiled-codec/141c418e0.c:46-69`: toma `FString.Num` y serializa ese `int32` positivo.
- `decompiled-codec/141c418e0.c:70-100`: detecta el NUL final, prepara los caracteres ANSI y serializa exactamente `Num` bytes. Para una cadena válida, `Num = L + 1`.
- `decompiled-codec/141c418e0.c:121-179`: la alternativa de longitud negativa y UTF-16 corresponde a caracteres no ASCII; no la sigue una dirección generada por el virtual anterior.

### Timestamp, buffer y longitud HMAC

- `decompiled-proof/14378f390.c:40-68`: el buffer y los flags parten de cero; se instala la vtable del writer y se activa el flag de escritura.
- `decompiled-archive-flags/141d79fe0.c:5-10`: el setter llamado con `1` sólo modifica el bit `0x02` del byte de flags `+0x28`.
- `decompiled-archive-flags/141d79fd0.c:5-10`: el setter llamado con `0` sólo limpia el bit `0x80`. Permanecen a cero el flag de carga, el flag `0x40` del FString y el flag `0x2000` de intercambio de bytes.
- `decompiled-proof/14378f390.c:69-87`: primero serializa el timestamp con tamaño `8`, después llama al serializador del FString.
- `cookie-hmac-disassembly.tsv:59-76`: con el flag de intercambio a cero, llama a `0x140b061a0` con tamaño `8`; no transforma el `double`.
- `decompiled-proof/140b061a0.c:15-16,33-42`: `0x140b061a0` copia exactamente `param_3` bytes y aumenta la posición y `Buffer.Num` en bytes.
- `cookie-hmac-disassembly.tsv:77-86`: antes de HMAC, `R8 = [RSP+0x30]` (puntero de datos) y `R9 = MOVSXD dword [RSP+0x38]` (`Buffer.Num`). La longitud de clave es `0x40`.
- `decompiled-proof/141d67550.c:110-127`: reserva `param_4 + 0x40`, copia `param_4` bytes del preimage y pasa `param_4 + 0x40` a SHA-1; así se demuestra que `param_4` son bytes.
- `decompiled-proof/141d67550.c:149-153`: escribe cinco words de digest, 20 bytes en total.
