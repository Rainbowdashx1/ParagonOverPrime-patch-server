# Welcome → carga del cliente

## Corrección al informe anterior

La atribución anterior de `this+0x80` como un booleano de `UPendingNetGame` era incorrecta. `NotifyControlMessage 0x143820900` se instala en una **vtable secundaria** que el constructor coloca en `Pending+0x28`:

```text
Pending+0x00 -> vtable principal 0x145415520
Pending+0x28 -> vtable secundaria 0x14539e1b8
secondary+0x18 = 0x14539e1d0 -> 0x143820900
Pending+0x40 -> inicio de una estructura URL de 0x68 bytes
```

Por tanto, el primer argumento de `NotifyControlMessage`, conservado en `RSP+78` y cargado en R12, es la base del subobjeto `Pending+0x28`. La instrucción:

```text
0x143821479: byte [R12+0x80] = 1
```

escribe realmente:

```text
(Pending+0x28)+0x80 = Pending+0xa8
```

Éste es el escritor buscado de `Pending+0xa8`. Se ejecuta después de enviar Netspeed y antes de salir del caso Welcome. El engine comprueba posteriormente `Pending+0xa8=1` y `Pending+0xa9=0` en `0x143a1f5cc/0x143a1f5d9`.

## Qué es realmente Pending+0x80

`Pending+0x40` es el inicio de la estructura URL. Su FString en offset URL+0x38 empieza en `Pending+0x78`; como todo FString de este código, ocupa dos qwords:

```text
Pending+0x78 = URL+0x38.data
Pending+0x80 = URL+0x38.Num/Cap
```

`Pending+0x80` no es un flag independiente. El tercer FString de Welcome se asigna a `Pending+0x78` mediante `0x140804c60`, que escribe su longitud/capacidad en `Pending+0x80`. Después `FUN_143a00230` copia URL+0x38 completo mediante `FUN_140805450`, que lee ese Num y los caracteres. Ése es el consumo demostrado del verdadero Pending+0x80.

No existe solapamiento problemático: el conflicto venía de interpretar R12 como Pending base en vez de Pending+0x28.

## Layout demostrado

```text
Pending+0x28  secondary vtable
Pending+0x40  URL+0x00, inicio de estructura de 0x68 bytes
Pending+0x68  URL+0x28 FString: mapa final
Pending+0x78  URL+0x38 FString: tercer campo Welcome
Pending+0x80  segundo qword de ese FString
Pending+0x88  URL+0x48 TArray<FString> Options
Pending+0x90  URL+0x50 Options.Num
Pending+0xa8  readyForTravel, escrito por Welcome
Pending+0xa9  joinSent, escrito por SendJoin
```

Los nombres `readyForTravel` y `joinSent` describen el uso observado en el engine, no símbolos recuperados del ejecutable.

## Campos de Welcome, en orden de wire

El caso Welcome lee tres FString y luego construye dos URL locales: una por defecto y otra mediante `FUN_143a26af0(defaultURL, textoDelCampo1, modo=1)`. El parser trabaja con cadenas `?`, `#`, array Options y los demás campos de la estructura URL.

### Campo 1

- Se lee inicialmente en `R12+0x40 = Pending+0x68 = URL+0x28`.
- Su texto se pasa como tercer argumento a `FUN_143a26af0`.
- Después se copia **únicamente parsed.Options** al array `Pending+0x88`.
- URL+0x28 se sobrescribe con el campo 2, por lo que el mapa/componentes del campo 1 no permanecen como mapa final.

El campo 1 es la fuente de opciones/URL. En particular, `LoadMap` consulta en estas Options `quiet` y `Game=`.

### Campo 2

- Se asigna finalmente a `Pending+0x68 = URL+0x28`.
- Antes de llamar a carga, `FUN_143a18120` valida/normaliza este FString y puede sustituirlo por la ruta resuelta.
- `FUN_143a00230` lo copia a la URL entregada a `UGameEngine+0x460`.
- Dentro de `0x143a15ee0`, si no existe la opción `quiet`, se copia URL+0x28 al campo de mapa actual del engine en `Engine+0x8b0`.

El campo 2 es el `map_name` efectivo.

### Campo 3

- Se asigna a `Pending+0x78 = URL+0x38`.
- Su Num/Cap está en Pending+0x80.
- Se conserva en las copias URL de `FUN_143a00230` y llega dentro de la estructura completa a LoadMap y al mundo.

Si se conservan los tres nombres ya usados para Welcome (`options`, `map_name`, `game_name`), el único orden compatible con estas operaciones es:

```text
wire: options/URL, map_name, game_name
```

Esta identificación de `game_name` es por correspondencia de campos: el destino URL+0x38 es un hecho, pero no se encontró un consumidor independiente que permita asignarle ese nombre semántico sin apoyarse en la correspondencia. No es la fuente de la opción `Game=`; ésa sale del array Options generado desde el campo 1.

## Pseudocódigo del receptor

```c
// notifyThis = Pending+0x28
readFString(notifyThis + 0x40);       // campo1 -> Pending+0x68
readFString(&tmp2);                   // campo2
readFString(&tmp3);                   // campo3

URL defaults = URL_ctor(NULL);
URL parsed = ParseURL(defaults, GetText(notifyThis+0x40), 1);

AssignString(notifyThis + 0x40, tmp2); // mapa final -> Pending+0x68
AssignString(notifyThis + 0x50, tmp3); // URL+0x38 -> Pending+0x78
CopyArray(notifyThis + 0x60, parsed.options); // Pending+0x88

SendNetspeed(connection);
notifyThis[0x80] = 1;                  // Pending+0xa8 = 1
```

## Resolución de travel+0x460

La vtable `0x1453a9eb8` pertenece al constructor enlazado al registro `UGameEngine`. Sus slots relevantes son:

```text
+0x450 = 0x143a02a10
+0x458 = 0x143a1f180  // tick que contiene esta transición
+0x460 = 0x143a15ee0  // operación LoadMap
+0x468 = 0x1435ffa70
```

La llamada queda tipada por el código como:

```c
urlCopy = FUN_143a00230(pending + 0x40);
result = gameEngine->vfunc460(worldContext, urlCopy, pending, &error);
pending->vfunc288(gameEngine, worldContext, result, &error);
worldContext->pending_1a0 = NULL;
```

`0x143a15ee0` recibe cinco argumentos: engine, contexto, URL, pending y salida de error. Usa URL+0x28 como mapa, URL+0x48/+0x50 como Options y vuelve a copiar la estructura URL antes de invocar `World+0x338`.

En la salida C aparecen `plVar15+0x115/0x116/0x118`; como `plVar15` es `longlong*`, equivalen a offsets byte `0x8a8/0x8b0/0x8c0`. Son, respectivamente, el estado de viaje, el FString del mapa actual y el FString del valor `Game=`.

### Opciones que afectan esta carga

- `quiet`: si está presente en Options, se omite la actualización del mapa actual y del valor `Game=` en el engine.
- `Game=`: sin `quiet`, su valor se obtiene con `0x143a3ddb0` y se conserva en `Engine+0x8c0`; si no está, ese campo se vacía.

Estas opciones proceden del campo 1 de Welcome, no del tercer FString.

## Monolith

Antes de LoadMap, `FUN_143a18120` normaliza y valida `Pending+0x68`.

1. `0x143a6dcf0` elimina una forma de prefijo `UEDPIE` cuando corresponde. Un nombre `Monolith` sin ese prefijo queda sin esa transformación.
2. `0x141dd2e40` devuelve 1 si el texto **no contiene `/`**, y 0 si contiene `/`.
3. Sin `/`, como `Monolith`, se entra en `0x141dd87d0`: obtiene raíces configuradas, enumera paquetes/candidatos y devuelve la ruta encontrada.
4. Con `/`, se usa la rama de validación directa de paquete/objeto; `0x141dd87d0` también contiene una rama directa para textos con `/`.

Por tanto, el cliente ya contiene resolución de nombre corto. **No hay una ruta adicional de protocolo específica para Monolith ni una comparación especial con Monolith en LoadMap.** El requisito es que el paquete sea localizable por las rutas configuradas; también se acepta una ruta con `/` que pase la validación directa.

### Mapa normal de la instalación examinada

El análisis posterior `analysis-game-transition/decompiled-map-selection/14198e1a0.c` fija la selección `3 -> "LV_Agolith_P"` y `101 -> "Monolith"`. Además, el fallback de `1414dbac0` cuando no encuentra una configuración válida devuelve `LV_Agolith_P`. El índice descifrado del pak contiene `Overprime/Content/Maps/Agolith/LV_Agolith_P.umap` y ningún `.umap` llamado Monolith. Para la ruta normal de esta instalación se configura `--game-map LV_Agolith_P`. Esto no reasigna los mapas de tutorial ni otros tipos de partida, que deben conservar su propia selección.

No se ejecutó el juego ni se comprobó el contenido de los assets instalados, así que queda sin verificar que el nombre corto `Monolith` se resuelva efectivamente en esta instalación. Esto es distinto de una limitación del protocolo.

## Indeterminados acotados

- Nombre semántico independiente de URL+0x38: destino y conservación demostrados; `game_name` es la correspondencia compatible con los tres campos, pero el sender de Welcome no quedó identificado para confirmarlo.
- Disponibilidad real del paquete Monolith y resultado de las rutas configuradas en runtime.
- Consumidores posteriores de URL+0x38 dentro del mundo ya cargado; se conserva en World+0x480 cuando `0x143a66b80` copia la URL, pero su significado posterior no se infiere.

## Evidencia

- `pending-layout.tsv`
- `welcome-fields.tsv`
- `transition-facts.tsv`
- `loadmap-url-usage.tsv`
- `monolith-resolution.tsv`
- `indeterminate.tsv`
- `welcome-receiver-disassembly.tsv`
- `pending-secondary-vtable.tsv`
- `ugameengine-vtable-travel-slots.tsv`
- `decompiled-loadmap-implementation/143a15ee0.c`
- `decompiled-welcome-helpers/143a26af0.c`
- `decompiled-package-resolution-branches/141dd87d0.c`
- `package-branch-test-disassembly.tsv`
- `verification.tsv`
