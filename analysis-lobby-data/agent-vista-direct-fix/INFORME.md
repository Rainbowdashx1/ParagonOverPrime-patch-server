# Vista: corrección directa en la entrada de pestaña

## 1. Objetivo, alcance y nivel de evidencia

**Objetivo:** explicar por qué Vista conserva placeholders/coreano con el cliente triple `1082d843…` y preparar, sólo si quedan cerrados objeto/ABI/control de flujo, un candidato que llame el setter original de Vista con un `HeroID` real.

**Alcance de escritura:** exclusivamente `analysis-lobby-data/agent-vista-direct-fix/`. No se editó producción, `patch_client.rs`, plantillas, ejecutables, documentación compartida ni otros directorios de análisis. No se lanzó Paragon/UI ni servicios.

**Etiquetas:**

- **Visual (usuario):** Vista sigue mostrando placeholder/coreano con el triple desplegado. Es un fallo visual reportado por el usuario, no una reproducción del agente.
- **Investigación:** guards, assets, decompilados, stub, bytes y hash de este informe.
- **Desplegado:** el cliente base de este análisis es el triple `1082d843…`; el candidato directo **no** está integrado ni desplegado.
- **Visual del candidato:** no evaluado.

La captura `captures/front/1798402346383-1-127.0.0.1_49881-packets.jsonl` contiene `hero_mastery_detail_info` con `hero_id=0` en las líneas 21 y 37. Las respuestas de las líneas 22–23 y 38–39 usan `1002` para Maestría, lo que no demuestra que Vista haya adquirido selección. La captura no incluye por sí sola el hash del cliente; la correspondencia con el triple es el contexto confirmado por el usuario y el estado desplegado.

## 2. Guard exacto que conserva los placeholders

Hay tres condiciones distintas; no deben resumirse como “pending es cero”.

### 2.1 Salida temprana cuando Vista ya está activa

`FUN_141934ea0` obtiene el índice actual y ejecuta:

```text
0x141934ec6  CMP EAX,ESI
0x141934ec8  JZ  0x141935133
```

Si Vista ya era la pestaña activa, retorna antes del getter de inventario, del hook común `0x141934f25` y de la rama Vista `0x141934f5c…`. Un hook situado únicamente en `0x141934f89` no cubriría este orden.

### 2.2 Objeto que espera `FUN_14197f7e0`

`view-update-disassembly.tsv` cierra la ABI y el objeto:

1. `RCX=Collection_Hero_View` al entrar; se conserva en RBX.
2. `FUN_1414ddc50(View)` obtiene `InventoryClientData` desde el contexto del widget.
3. `FUN_140e934f0` devuelve pending `InventoryClientData+0x28`.
4. `FUN_141d86cb0(ECX=low32(pending))` valida estructuralmente el `FName`.
5. Si pasa, escribe `View+0x260=HeroID`, llama `FUN_1419785d0(View,HeroID)` y después `FUN_141980870(View,HeroID)`.

El guard de `0x141d86cb0` es exactamente:

```text
ECX >>= 16
AL = ECX < global_max+1
```

No es una comparación `HeroID != 0`. Por tanto, “superar este guard” no basta para asegurar contenido.

### 2.3 Lookup de Overview y setters reales

`FUN_1419785d0` consulta `FUN_141444c90(HeroOverviewMap+0xd98,HeroID)` y sólo ejecuta el cuerpo si el resultado no es `-1`. Sin fila de Overview no llega a los setters de texto/stats aunque el guard estructural haya pasado.

Con una fila real:

- `row+0x20 / HeroSubName` se escribe en `View+0x270`, `Bind_TXT_Hero_Desc`.
- `row+0x30 / HeroDescription` se escribe en `View+0x278`, `Bind_TXT_HeroSubTitle`.
- Las stats alimentan los seis widgets reales.
- `FUN_141980870` recibe el mismo `HeroID` y actualiza las seis habilidades.

Los assets locales tienen filas `1001`, `1002`, etc., con textos y stats; los héroes registrados de la lista tienen correspondencia de Overview en `hero-catalog.tsv`. Por eso el fallback debe obtener el ID de un slot real, no escribir un número arbitrario distinto de cero.

El asset Vista contiene los defaults observados: coreano repetido en `Bind_TXT_Hero_Desc` y `Text Block` en `Bind_TXT_HeroSubTitle`. Si los setters no llegan, esos valores permanecen. Evidencia: `guard-flow.tsv`, `object-map.tsv` y los hashes de assets en `asset-hashes.sha256`.

## 3. Settings `+0x50`: alcance demostrado

- La apertura completa original `FUN_141938f80` sí exige `settings+0x50==0`: `0x141938ff5` obtiene settings, `0x141938ffa` compara el byte y `0x141938ffd` salta la selección si no es cero.
- El lifecycle desplegado reproduce ese guard antes de autoseleccionar.
- `FUN_14197f7e0` y `FUN_141934ea0` no consultan settings.
- `FUN_141935b90`, receptor que también llama Vista, sólo aplica el guard de `FName` antes del setter; tampoco exige settings.

Por tanto, settings puede impedir autoselección en la apertura original, pero **no es el guard directo de placeholder dentro de Vista**. No se afirma que su valor explique el fallo runtime ni se atribuye un writer. El barrido raw genérico de escrituras a desplazamiento `0x50` produjo 61.362 coincidencias sin ownership demostrable y se descartó como evidencia.

El candidato no lee ni escribe settings y conserva intactos el guard y los bytes de la apertura original. `settings-analysis.tsv` separa estos hechos. La medición del valor/writer queda en el handoff de sonda.

## 4. Candidato directo

### 4.1 Punto de entrada

Se sustituye el salto temprano completo de seis bytes:

```text
VA:          0x141934ec8
raw:         0x19344c8
original:    0F 84 65 02 00 00    JZ 0x141935133
candidato:   E9 A3 0F C4 FE 90    JMP 0x140575e70 + NOP
```

El stub entra mediante `JMP`, sin dirección de retorno añadida. Al final restaura `EAX=currentIndex`, ejecuta de nuevo `CMP EAX,ESI` y reproduce las dos salidas:

- igual índice: `JZ 0x141935133`, epílogo original;
- índice distinto: `JMP 0x141934ece`, continuación original con EAX restaurado.

Esto cubre tanto “Vista ya activa” como “cambio desde otra pestaña” siempre que se invoque `FUN_141934ea0`.

### 4.2 Selección y setter

Sólo actúa si `SIL==1` (Vista). Obtiene `InventoryClientData` una vez y elige en este orden:

```text
Collection_Hero+0x284       selección actual/manual del widget
InventoryClientData+0x28    pending dirigido
Collection_Hero+0x2d8
  -> Collection_Hero_List+0x278
                             selección conservada en lista
InventoryClientData+0x30    selección almacenada
FUN_14194ef00(list)          primer HeroID real del slot, sólo si todo lo anterior es cero
```

Con un héroe válido disponible:

```text
Collection_Hero+0x284 = hero
FUN_141501e00(inventory, hero)       // pending original
FUN_14197f7e0(Collection_Hero+0x2e0) // setter original Vista
```

Si falta inventory/lista/héroe o el helper devuelve cero, conserva el flujo original sin inventar IDs. `FUN_14194ef00` devuelve `slot+0x264` del índice cero y valida la clase del slot.

### 4.3 Selección manual y recursión

- Un widget/lista/pending/selected existente tiene prioridad sobre el fallback; no se sobrescribe por el primer slot.
- No emite `delegate+0x378`, no registra delegates y no llama apertura, modelo o `FUN_141934ea0`.
- En un cambio a Vista, el hook común posterior `0x141934f25` encuentra `Collection_Hero+0x284!=0` y retorna; no añade un segundo broadcast.
- En Vista ya activa, se vuelve directamente al epílogo original.
- El lifecycle posterior ve pending/selected no cero y sale por su dedupe.
- Los cuatro calls nuevos son getter inventory, helper primer slot, pending setter y Vista setter. `FUN_14197f7e0` actualiza widgets/datos y no tiene un camino directo de vuelta a `FUN_141934ea0`; el asset Vista no aporta una llamada `Switcher_Tab`/`SelectHeroSlot`.

La ruta queda cerrada a nivel estático; no se afirma que toda reacción runtime futura de UMG quede excluida sin sonda.

## 5. ABI y stack

En el sitio original, el prólogo de `FUN_141934ea0` deja `RSP mod16=0`. Como el hook usa `JMP`, el stub conserva ese valor. `SUB RSP,0x40` mantiene alineación antes de cada `CALL`.

- `RSP+0x00..0x1f`: shadow space Windows x64.
- `RSP+0x20`: índice de pestaña actual guardado/restaurado.
- `RSP+0x28`: `HeroID` local.
- `RSP+0x30`: `InventoryClientData`.
- `RSP+0x38`: `Collection_Hero_List`.
- RDI/RSI se leen y los callees los conservan; RBX/RBP/R12–R15 no se modifican.

`abi-control-flow.tsv` contiene el contrato completo; `layout.tsv` y `ghidra-disassembly.tsv` muestran cada instrucción.

## 6. Bytes, cueva y no solape

Stub final: **256 bytes**.

```text
raw  0x575470–0x575570 (fin exclusivo)
VA   0x140575e70–0x140575f70 (fin exclusivo)
```

Ocupa la cola libre de la cueva ya validada, sin buscar otra:

- selección218: raw `0x575331–0x57540b`;
- onboarding81 reubicado: raw `0x575410–0x575461`;
- separación onboarding→Vista: 15 bytes;
- Vista directo: raw `0x575470–0x575570`;
- cola restante hasta `0x575600`: 144 bytes.

Lifecycle permanece en su cueva independiente. `region-check.tsv` incluye stubs y todos los hooks del triple más este candidato: no hay solapes.

Archivos de integración:

- `stub.hex`: 256 bytes canónicos.
- `candidate-patch.tsv`: precondiciones y sustituciones raw/VA.
- `layout.tsv`: instrucciones y relativos.

## 7. Hash en memoria sobre el triple actual

Base verificada directamente:

```text
E:/SteamLibrary/steamapps/common/Overprime/Overprime/Binaries/Win64/ParagonClient-Win64-Shipping.exe
SHA-256 1082d8438c04310c077ecd680bfc0b85f25cc0717d652b9604e7040df91b13d7
length   107000712
```

Se aplicaron sólo hook+stub en una copia en memoria:

```text
SHA-256 candidato ff2c1173fa04a02397b95d7ba8f0ca2331219a8690befd4938755477fba8d295
posiciones cambiadas 262 = 256 bytes de stub + 6 bytes de hook
```

`candidate-diff.tsv` contiene exactamente dos rangos. No se escribió un ejecutable candidato. `candidate-input-hashes.tsv` registra el hash del stub binario y del hook; `artifact-hashes.sha256` registra los archivos de texto de entrega.

Hashes de los assets citados:

```text
Collection_Hero_View.uasset  5ee29d3d8a3b57c4c448501d7780bc21768dc4c7f8418b2c8e3fae84968bb17a
Collection_Hero_View.uexp    40581af752a5effe4027623025eff8f04b1ddcc69c50858a86a3c00f382612d3
Collection_Hero.uasset       62eed64ba73d3673e1cf981dc20a7c0b47a3f824af49708afa5662f8b89f06ee
Collection_Hero.uexp         e6a05dd1bcbc71079a16a1529bbda558c8fc643d9f1118e94fe4c4aa33a171ca
```

## 8. Validaciones ejecutadas y resultados reales

### Ghidra

Todas las pasadas usaron `-noanalysis -readOnly` y rangos dirigidos.

- `OverprimeParallel`: decompilados iniciales de Vista, tab entry, apertura, helper, settings; referencias de Vista; guard `FName` mediante función descubierta sin `.pdata`; callers adicionales.
- `OverprimeQuick`: entry/epílogo y validación final cuando `OverprimeParallel` quedó bloqueado por otro agente. No se creó una copia temporal fuera del directorio asignado.
- `ghidra-candidate.log`: pasada final sin errores.
- `ghidra-summary.tsv`: `status=ok`, stub256, cuatro destinos `0x1414ddc50`, `0x14194ef00`, `0x141501e00`, `0x14197f7e0`, retorno same-tab `0x141935133`, continuación `0x141934ece`, `settings_access=none`.
- `ComposeVistaInMemory`: exigió SHA triple, bytes originales del hook, cueva `CC`, capacidad y no solape antes de calcular el hash.

### Comandos auxiliares

- `sha256sum` sobre Steam: base triple exacta antes de la composición.
- `sha256sum` sobre los cuatro assets y artefactos: archivos `asset-hashes.sha256` y `artifact-hashes.sha256`.
- Consulta read-only de procesos: cinco servicios existentes con sus argumentos; ninguno fue iniciado, detenido o modificado. No se detectó `ParagonClient` en esa consulta.

### Fallos corregidos durante la investigación

1. Primera redirección de log sin directorio de salida: Ghidra no llegó a ejecutarse; se creó el directorio propio.
2. `ScanOffsetStores` ausente del `scriptPath`: la pasada fue rechazada antes de ejecutar scripts; se copiaron los scripts al directorio propio y se repitió.
3. Bloqueo de `OverprimeParallel`: no se usó una copia externa; las consultas restantes pasaron a `OverprimeQuick`.
4. Tres relativos Java `long` en varargs: generación inicial sin artefactos; se convirtieron a `int` rel32 y se repitió toda la validación.
5. Primera consulta PowerShell con expansión Bash de `$_`: salida inválida descartada; se repitió con quoting correcto.
6. El barrido genérico de `+0x50` fue demasiado amplio y no permitió atribuir writers; no se usó para la conclusión y su TSV se elimina en limpieza.

## 9. Archivos creados/modificados

**Investigación:**

- `INFORME.md`.
- `guard-flow.tsv`, `object-map.tsv`, `settings-analysis.tsv`, `abi-control-flow.tsv`, `evidence-status.tsv`.
- `decompiled-*/`, `*-disassembly.tsv`, `direct-hook-site.tsv`, `view-references.tsv`, `function-ranges.tsv`.
- `ghidra-*.log`, `ghidra-disassembly.tsv`, `ghidra-summary.tsv`.
- `asset-hashes.sha256`, `artifact-hashes.sha256`.
- `scripts/`: generadores y validadores reproducibles.

**Artefacto de prueba no desplegado:**

- `stub.hex`, `layout.tsv`, `candidate-patch.tsv`, `candidate-sha256.tsv`, `candidate-diff.tsv`, `candidate-input-hashes.tsv`, `region-check.tsv`.

No se creó ningún archivo de fuente de producción ni vector de protocolo.

## 10. Límites y handoff

### Pendiente de runtime/visual

1. El candidato no está integrado ni desplegado y no se afirma funcionamiento visual.
2. Cubre los dos órdenes de `FUN_141934ea0`, pero si la primera presentación de Vista nunca invoca esa función, este punto no se alcanza. Debe medirse antes de atribuir suficiencia.
3. Las tablas locales respaldan filas reales para héroes registrados; el lookup runtime y los setters deben observarse para cerrar la sesión concreta.
4. El valor y writer runtime de `settings+0x50` no quedaron atribuidos. No se eliminó ese guard.
5. En el camino same-tab se conserva el retorno original para modelo/animaciones; el candidato añade selección/pending y el setter directo de Vista, no una apertura completa.

### Campos solicitados a agent81 para su sonda general

No se creó una sonda propia. Para coordinar con la sonda de agent81, medir en la sesión actual y, si se integra el candidato, repetir:

- Entrada `FUN_141934ea0`: hit/count, `SIL`, `EAX=currentIndex`, same-tab y destino de salida.
- `Collection_Hero`: puntero, `+0x284`, `+0x2d8`, `+0x2e0`.
- Lista: `+0x278`, número de hijos de `+0x298` y salida `FUN_14194ef00`/`slot+0x264`.
- `InventoryClientData`: puntero, `+0x28` y `+0x30` antes/después del hook común y del directo.
- Settings: puntero devuelto por `FUN_1414df2a0`, byte `+0x50` en apertura original/lifecycle y call stack del writer si se captura.
- Vista: pending low/high, resultado AL de `FUN_141d86cb0`, índice devuelto por `FUN_141444c90`, `View+0x260` y conteo de llamadas a `FUN_1419785d0/FUN_141980870`.
- Candidato directo: héroe elegido y rama de prioridad, hit/reentry count y destino same/different-tab.

### Integración propuesta para el orquestador

Partiendo exclusivamente del triple SHA `1082d843…`, aplicar `candidate-patch.tsv` con `stub.hex`; exigir SHA final `ff2c1173…` y diff exacto de 262 posiciones. La prueba manual debe cubrir Vista inicial, cambio fuera/dentro de Vista, selección manual posterior y reapertura. Ningún resultado debe etiquetarse **Visual** hasta la confirmación del usuario.

## 11. Limpieza

No se crearon procesos, servicios, proyectos Ghidra temporales ni artefactos en `server/target`. Los cambios transientes de Ghidra se descartaron por `readOnly`. El barrido genérico `offset-50-stores.tsv` se elimina por no ser evidencia útil. Los servicios activos quedaron intactos.
