# Auditoría del crash de population-probe `cdfc9acd…`

**Investigación + corrección del decoder. Sin nuevo candidato, despliegue, ejecución del cliente ni prueba UI.** El cliente estable fue restaurado por el orquestador a `52adeea1…`; esta auditoría no toca esa instalación.

## 1. Evidencia preservada y alcance

Archivo real conservado sin modificar:

```text
analysis-lobby-data/agent-selection-runtime-probe/population/probe-crash-cdfc9acd.bin
SHA-256 cfb810a5ffc5ce79fb5ec06e5354ba5847c12ce97381a30327a4bd97c4d169e1
Tamaño exacto: 256 bytes, un registro
```

Candidato auditado, también sin cambios:

```text
server/target/agent-population-probe-integration/ParagonClient-Win64-Shipping-population-probe.exe
SHA-256 cdfc9acd05cc326d07a716fc36723d39272228882d19870622af92d380a533dc
```

Se leyeron el blob, layout, generador, decoder e informe original. El EXE real se importó sin autoanálisis en un proyecto temporal y se abrió con `-noanalysis -readOnly`. La salida está en `actual-probe-writer-disassembly.tsv`, `native-*-disassembly.tsv`, `decompiled/` y `native-audit-summary.tsv`. Las definiciones transientes de funciones fueron descartadas por Ghidra al cerrar.

Al auditar, `direct-tabs/probe.bin` ya era otro archivo de 256 bytes con el mismo SHA `cfb810a5…e1` que la copia de crash. Ambos se conservaron. El SHA histórico `760e7dc5…` del informe inicial corresponde a la sesión v2 anterior, no al archivo actual.

## 2. Qué contiene realmente el único registro

| Offset | Valor | Interpretación demostrada |
|---:|---:|---|
| `0x00` | `OPRP0003` | Magic v3 |
| `0x08` | 21 | Entrada de catálogo |
| `0x0c` | 256 | Tamaño correcto |
| `0x10` | 2 | Secuencia de la primera entrada; el resumen en memoria tomó secuencia 1 |
| `0x18` | 1 | `population_id=1` |
| `0x20` | 8 | **`catalog_index=8`**, no subtype ni fail_mask |
| `0x28` | 0 | Clase nula |
| `0x48` | 0 crudo | `first_fail` no escrito; rama de filtros no ejecutada |
| `0x4c` | 0 crudo | `fail_mask` no escrito; rama de filtros no ejecutada |
| `0x50` | 0 crudo | `disabled` no muestreado |
| `0x7c` | 0 | `class_valid=0` en la implementación significa clase nula |
| `0x80` | `0x28c7e654300` | list no nulo en esa ejecución |
| `0x88` | `0x28c09bde500` | catalog no nulo en esa ejecución |

El resto de los campos de filtros también es cero por inicialización, no por una medición nativa. La salida corregida está en `decoded-crash.tsv` y marca esos campos como `not_sampled`.

El control de flujo permite recuperar además:

- catalog, data y metadata eran no nulos; `catalog_data` era no nulo;
- `catalog valid_count>0` e `iterator_max>8`;
- los bits 0–7 no generaron entradas y el bit 8 fue el primero ocupado encontrado;
- la entrada ocupada 8 tenía `class=0`, por lo que el constructor nativo también la habría saltado;
- se llamó al writer con esta entrada y se escribió un registro completo.

El archivo no prueba que `CloseHandle` o el `RET` del writer terminaran. El intervalo de crash abarca desde después de la escritura efectiva hasta antes de cualquier segundo registro/resumen/v2.

## 3. Cabecera: error confirmado del decoder y del informe, no escritura equivocada de fail_mask

`init_record` escribe en `0x1468d406d` el DWORD `R9D` en `[record+0x20]`. Para tipo21 el llamador pone `R9D=0`.

Después, `0x1468d4369` ejecuta:

```asm
MOV dword ptr [RDX + 0x20], EDI
```

`EDI` es el índice del bit del catálogo. Por tanto, para tipo21 el offset `0x20` se reutiliza deliberadamente como `catalog_index`; el valor 8 es coherente con el primer bit ocupado.

Los fallos se escriben en otro lugar y sólo para clase no nula:

```text
0x1468d46cd  MOV [entry+0x4c],R10D   // fail_mask
0x1468d46d1  MOV [entry+0x48],R11D   // first_fail
```

No hay escritura de bit8 en `0x20` desde `compute_failures`. El error estaba en describir `0x20` como subtype común a todos los v3 y en rechazar entradas con índice distinto de cero. Ese error impedía leer el crash, pero no podía cerrar el juego.

## 4. Iterador, punteros y límites

El constructor nativo `0x14197f830` y la sonda usan la misma estructura:

```text
data       = *(catalog+0x28)
bits       = catalog+0x38 inline o *(catalog+0x48)
max        = *(catalog+0x50)
stride     = 0x18
class      = data + index*0x18 + 8
```

Evidencia nativa: `0x14197fa80–0x14197fa88` carga base/clase y comprueba null; los bucles de bits anteriores recorren bits puestos. Sonda: `0x1468d42a2–0x1468d42fd` prepara punteros/límite; `0x1468d4303–0x1468d439e` comprueba índice, bit y clase.

Guardas de la sonda:

- catalog/data/metadata nulos, valid_count<=0, catalog_data nulo o iterator_max<=0 terminan el recorrido;
- antes de leer bitset exige `0 <= EDI < min(iterator_max,4096)`;
- antes de crear una entrada exige menos de 64 registros;
- sólo lee `catalog_data+EDI*0x18+8` cuando el bit está puesto;
- clase nula salta directamente al writer sin llamar getters de héroe;
- row nula impide leer campos de row y llamar disabled/banned;
- panel/child null tienen guardas y sentinel.

No se encontró un off-by-one o lectura fuera de los límites en el recorrido observado. Estas guardas presuponen que los objetos nativos no nulos siguen siendo válidos; no sustituyen la validación UObject.

## 5. ABI, stack y continuidad tras llamadas

La tabla `call-site-audit.tsv` cubre cada getter, writer y las tres APIs de archivo.

- El observador guarda RBX/RBP/RDI/RSI/R12–R15 y reserva `0x608`. Con entrada Windows `RSP mod16=8`, queda `RSP mod16=0` antes de cada CALL.
- Registros de 256 bytes: resumen `RSP+0x40`, panel `+0x140`, entrada `+0x240`. Locales usados llegan hasta `+0x3f7`, dentro del frame `0x608`; shadow space `+0x00..+0x1f` no se solapa.
- `init_record` hace PUSH/POP RDI, por lo que el índice sobrevive a la inicialización aunque usa RDI para `REP STOSQ`.
- HeroFName, overview, role, row y firstHero guardan sus salidas en locales antes de reutilizar registros volátiles. Row se guarda antes de desreferenciarla.
- R10D/R11D acumulan mask/first_fail sin ninguna llamada intermedia hasta almacenarlos.
- Writer `0x1468d3730`: PUSH RBX, SUB `0x50`, ADD `0x50`, POP RBX y RET balanceados. No escribe RDI/RSI/R12–R15; las APIs Win64 deben preservarlos.
- CreateFileW tiene sus tres argumentos de pila en `+0x20/+0x28/+0x30`; handle en `+0x38`. WriteFile usa byte-count en `+0x40` y overlapped null en `+0x20`, sin solapar el handle. CloseHandle recarga el handle desde `+0x38`.
- Tras writer de entrada, la sonda ejecuta `INC EDI` en `0x1468d46f5` y vuelve al bucle. No hay evidencia estática de que writer o `init_record` pierdan el índice/contexto.

El getter `FUN_1415c90b0` usa únicamente RAX/RCX/RDX/R8/R9/R10 en su desensamblado, así que tampoco destruye EDI ni los contextos no volátiles. Los demás getters son funciones nativas Windows x64; no se encontró una convención personalizada en sus thunks.

## 6. Defecto de seguridad confirmado en la sonda

El constructor nativo no llama HeroFName sólo con `class!=0`. Antes ejecuta:

```text
0x14197fa91  lee class+0x0c (object index)
0x14197fa95–0x14197facf  resuelve GUObjectArray
0x14197fad2–0x14197fad7  comprueba flags y salta si el objeto no es válido
0x14197fae5  sólo entonces CALL 0x1415c90b0
```

La sonda hace:

```text
0x1468d43b9  TEST RSI,RSI
0x1468d43bc  JNZ 0x1468d43ca
0x1468d43ca  marca class_valid=1 y processed++
0x1468d43f2  CALL 0x1415c90b0
```

El getter comienza en `0x1415c90b0` leyendo `[RCX+0x788]`. Por tanto, la sonda puede desreferenciar una clase no nula que el constructor habría excluido. La omisión de la guarda y el significado incompleto de `class_valid=1` son hechos confirmados.

También se confirmó una diferencia de orden: para acumular máscaras, la sonda llama role/row aunque overview haya fallado o el rol haya rechazado; el nativo hace short-circuit. Row/disabled/banned sí tienen guarda de row nula. El registro disponible no llegó a ejecutar ninguna de esas llamadas para índice8.

## 7. Causa del crash: confirmada frente a hipótesis

**Confirmado:**

1. El decoder/informe inicial interpretaban mal `0x20`; el registro es una entrada válida con índice8 y clase nula.
2. No hay fail_mask=8 ni disabled=8 en ese registro.
3. La sonda omite la guarda UObject antes del primer getter por entrada y ejecuta más lookups que el camino nativo con filtros fallidos.
4. No se completó una población: faltan resumen, panel y eventos v2 posteriores.

**Hipótesis principal, no confirmada como instrucción del crash:** una entrada posterior no nula pero inválida llega a `0x1468d43f2` y falla dentro de `FUN_1415c90b0`, empezando por la lectura `class+0x788`. Es compatible con escribir sólo la entrada nula8 y con repetirse el cierre, pero el log no contiene el índice/puntero de esa entrada siguiente ni una dirección de excepción.

**No cerrado:** el archivo no distingue un fallo en CloseHandle/epílogo del primer writer, una corrupción posterior del iterador, HeroFName/overview/role/row/disabled/banned de una entrada posterior o el camino de resumen/panel. El análisis estático no encontró un fallo de stack/índice en el writer, pero eso no sustituye un crash dump con RIP/registros.

En consecuencia, no se puede cerrar una corrección de forma estática exhaustiva y **no se generó otra versión**. `patch_client.rs`, el generador/blob y el candidato cdf permanecen sin cambios. Tampoco se debe reinstalar cdf como si esta auditoría lo hubiera reparado.

## 8. Qué puede afirmarse sobre disabled bit8

Nada sobre el estado disabled de los héroes a partir de este registro.

- `0x20=8` es índice de catálogo.
- `fail_mask` real está en `0x4c`; vale cero crudo porque nunca se calculó.
- `first_fail` en `0x48` y `disabled` en `0x50` también son ceros de inicialización/no muestreados.
- La clase nula impidió HeroFName, row, IsHeroDisabled e IsHeroBanned.

No puede afirmarse “todos fallan disabled/state”, ni que el mapa `metadata+0x28` esté vacío, ni que haya 41 entradas o cero candidatos. Sólo queda demostrado un slot ocupado con clase nula en índice8 y la terminación antes de completar la población.

## 9. Corrección entregada y validación offline

Se modificó únicamente `population/decode_population_probe.rs`:

- elimina el rechazo de `type21` con `0x20!=0`;
- trata `0x20` como `catalog_index`;
- presenta filtros de una clase nula como `not_sampled`;
- añade al autotest una entrada nula con índice8 y la comprobación `disabled=not_sampled`.

SHA-256 del decoder corregido:

```text
2941ddfe0933f7cf77795a48ab759b703ffe9e5c3459596a9720e28b30e0c4a2
```

Resultados reales:

```text
rustc --edition=2021 -O .../decode_population_probe.rs ...: ok
--self-test: ok (13 v2 + 2 entradas + resumen/panel)
probe-crash-cdfc9acd.bin: 1 registro decodificado, 2 warnings (summary/panel ausentes)
magic inválido y registro parcial: rechazados por el autotest
```

No se creó harness de una versión nueva porque no se alcanzó el requisito de causa/corrección exhaustiva. Las pruebas de iteradores nulos/vacíos/41 entradas para un candidato corregido quedan pendientes de que el orquestador decida el siguiente diseño.

## 10. Archivos, límites y limpieza

Creados en `population/crash-analysis/`:

- `INFORME.md`;
- `AuditPopulationCrash.java` y `actual-probe-writer-disassembly.tsv`;
- `native-audit-summary.tsv`, `native-*-disassembly.tsv`, `decompiled/`;
- `call-site-audit.tsv` y `decoded-crash.tsv`.

Modificado: `population/decode_population_probe.rs`. El informe/manifiesto inicial reciben sólo correcciones documentales para no seguir describiendo `0x20` como subtype de entrada ni recomendar cdf para otra prueba.

Se eliminan el proyecto `crash-audit-ghidra` y EXE/PDB temporales del decoder. No se tocaron servidor, respuestas, Steam, client-patched, docs compartidas ni servicios. No hubo descargas/instalaciones, procesos de juego ni automatización UI.

**Handoff:** revisar primero la hipótesis de guarda UObject y el intervalo de crash anterior. No pedir otra ejecución UI hasta decisión del orquestador. Para afirmar la instrucción culpable haría falta evidencia de excepción (RIP/registros/dump) o una reproducción local del código con memoria controlada; el registro único no la proporciona.
