# Lobby Equipment tras 131b: brecha anterior al handler

**Investigación. Sin parche, instalación, UI ni cambios de producción.** El cliente activo `131b…` contiene correctamente el fallback HeroID. La ausencia persistente de `lobby_inven_change_equip` obliga a medir antes de `0x1419173a0`: la actualización de Aspectos puede producir preview, “Objeto en posesión” y Equipment visible sin haber instalado nunca su delegate OnClicked.

## Resultado

1. **El fallback 131b está instalado y es binariamente correcto.** Steam y `client-patched` son `131b0bd1…`; hook, stub R8 y segundo guard HeroID fueron releídos. La captura `1798500468260-6-127.0.0.1_58911-packets.jsonl` no contiene `lobby_inven_change_equip`.
2. **El único writer directo del callback Equipment es `0x141937b6c`.** Está dentro de `0x141937880`, cuya ruta exige tab activa 0/1 y héroe poseído. Escribe el thunk `0x141919020` en `Bind_BTN_Equipment+0x2a0`.
3. **La actualización tab 2 (`0x141937240`) no instala ese callback.** Si `HasSkin=false`, escribe delegates de compra en `+0x310/+0x318`; si `HasSkin=true`, actualiza texto, precios/estado y visibilidad, pero no `Equipment+0x2a0`.
4. **Existe una ruta estructural sin binding:** abrir/usar directamente Aspectos sin una actualización previa de tab 0/1 deja el delegate ausente. El click no puede alcanzar `0x1419173a0`; por tanto, el fallback HeroID de 131b no cambia nada en ese caso.
5. **La estática no puede afirmar que eso ocurrió en la sesión.** Si Overview/tab 0/1 se actualizó antes con héroe poseído, el delegate persiste al entrar en tab 2. En ese caso haría falta medir ButtonState/Enabled/hitability. Esta distinción requiere una lectura pasiva mínima, no otro fallback.
6. **“Objeto en posesión” no prueba delegate ni hitability.** El texto `Bind_Text_Owned` (`Collection_Hero+0x358`) y Equipment (`+0x340`) tienen writers distintos. `TextButton_Positive_new_C` añade además `ButtonState+0x260` y Enabled `+0x261`.
7. **Draft sigue siendo una V positiva separada.** Tarjetas base/no base, selección de El corazón helado y modelo funcionan mediante `OPDraftSkinSelectWidget -> SelectHeroSkin158/PS91`; esta investigación no toca esa ruta.

Entrega: causa estática prioritaria + plan de instrumentación de tres puntos. No se entrega candidato binario.

## 1. Alcance y evidencia activa

Sólo se creó este informe y material temporal bajo `server/target/agent-lobby-equip-gap/`, eliminado al terminar. No se editó producción, `patch_client`, cliente instalado, servidor, rooms/Overprime/lobby/estado/docs compartidos. No se instaló, ejecutó UI, reiniciaron servicios ni descargó contenido. El otro frente de bots no fue tocado.

Hashes directos:

```text
Steam activo          131b0bd11a755248339c14ac31c2f80ef28679fb67d36293027d228cfc56972e
client-patched activo 131b0bd11a755248339c14ac31c2f80ef28679fb67d36293027d228cfc56972e
candidato retenido    131b0bd11a755248339c14ac31c2f80ef28679fb67d36293027d228cfc56972e
virgin de referencia  6b1abb00239a9f83625edf8942feaf6940dc80ee7b2aaa9f1f0933242325bde4
```

V nueva aceptada: Aurora/El corazón helado cambia preview/modelo y muestra “Objeto en posesión”, pero no queda predeterminado; doble click tampoco. Draft sí selecciona y cambia el modelo. La ausencia de request incluye la captura `1798500468260-6…`.

## 2. Binding Equipment: writer único y condición

La referencia global a `0x141919020` produjo únicamente:

```text
0x141937b6c  LEA RCX,[0x141919020]
```

Dentro de `0x141937880`:

1. Obtiene el índice de tab con `FUN_143156e50(Collection_Hero+0x2b8)`.
2. Sólo continúa si el índice es menor que 2.
3. Obtiene `HasHero(HeroID, includeRotation=false)`.
4. En la rama poseída prepara el callback Equipment.
5. En `0x141937b77` carga `Collection_Hero+0x340`; en `0x141937b7e` suma `0x2a0`.
6. Copia la estructura del delegate cuyo código es `0x141919020`.

Desensamblado activo/original:

```asm
0x141937b6c  LEA RCX,[0x141919020]
0x141937b77  MOV RAX,[RSI+0x340]
0x141937b7e  ADD RAX,0x2a0
...
```

El thunk es simplemente:

```asm
0x141919020  JMP 0x1419173a0
```

Por tanto, `Equipment+0x2a0 == 0x141919020` es el dato mínimo que demuestra binding nativo. El objeto capturado asociado está en la estructura siguiente del delegate y debe conservarse.

## 3. Tab 2 actualiza preview sin garantizar binding

`0x1419368a0` distribuye la selección según la tab:

```text
tab 1 -> 0x141937880       // incluye binding Equipment
tab 2 -> Collection_Hero+0x294 = SkinID
         0x141937240       // detalle Aspectos
tab 3 -> 0x141936ac0
```

En `0x141937240`:

- `HasSkin=false`: configura callbacks de compra en los botones `+0x310/+0x318`, incluidos sus campos `+0x2a0`.
- `HasSkin=true`: escribe el texto de posesión y continúa a precios, equipped, display y visibilidad.
- No existe referencia a `0x141919020` ni escritura de `Collection_Hero+0x340 + 0x2a0` en esta rama.

El constructor de lista `0x141980ae0` tampoco instala delegates Equipment: acepta pending HeroID o `Collection_Hero_Skin+0x264`, genera tarjetas y actualiza preview. Esto explica por qué las seis tarjetas y el modelo pueden funcionar con el botón aún sin callback.

### Consecuencia para 131b

131b empieza a ejecutar código útil sólo después de:

```text
OnClicked Equipment -> 0x141919020 -> 0x1419173a0
```

Si OnClicked está vacío o el botón no emite, el hook `0x1419173cb` nunca se ejecuta. La V negativa posterior no invalida el fallback; demuestra que no era suficiente.

## 4. Texto, visibilidad y estado de botón son datos distintos

### 4.1 Widgets

Se exportaron propiedades reales de `Collection_Hero` y `TextButton_Positive_new`:

- `Bind_WidgetSwitcher_Buttons` tiene `ActiveWidgetIndex` y páginas de compra/owned/otros estados.
- `Button_Owned`, `Equipment` son `SizeBox`.
- `Bind_BTN_Equipment` es `TextButton_Positive_new_C`.
- `Bind_Text_Owned` es texto independiente.
- El CDO de `TextButton_Positive_new_C` deriva de `OPTextButtonBase`/`OPButtonBase` y no serializa un `DefaultButtonState` específico para Equipment.

Hashes de la nueva extracción del botón:

```text
TextButton_Positive_new.uasset  d07ee389533b36c1cb4f0c44428f3a2b0baf0c607ec7fd92e293170810188af0
TextButton_Positive_new.uexp    136f980e826cf5295246083483085ba82a7f45e8fd3b35a30427c8e89d503740
```

Índice y directorio PAK conservaron SHA-1 válido.

### 4.2 Texto de posesión

En la rama `HasSkin=true`, `0x141937240` selecciona `UI.Giftbox_Result_Duplicate` para una no base ordinaria. La clave corresponde al texto “Objeto en posesión”. La escritura usa `Collection_Hero+0x358` mediante la llamada virtual de texto.

Ese writer no consulta ni escribe `Equipment+0x2a0`. Ver el texto demuestra la rama de posesión, no que Equipment tenga callback o acepte input.

### 4.3 Visibilidad

Para Aurora `1016003` con los hechos ya cerrados:

```text
HasHero=true, HasSkin=true
grade201 -> ruta especial grade200=false
Category=Both, Sell_Type=1 -> display=true
IsEquipped=false para una selección aún no aplicada
```

el flujo de `0x141937240` escribe `SetVisibility(0)` en Equipment; el valor 0 es Visible. Los writers que producen otros estados son:

- `0x1419376e0/0x1419376e2`: valor 1/Collapsed para SkinID cero o display no admitido, y otras ramas de equipped/posesión;
- rama `HasHero=false || HasSkin=false`: valor 2/Hidden;
- al final, la rama poseída vuelve a escribir Visible.

Si visualmente Equipment está oculto en la sesión, deben medirse también `Bind_WidgetSwitcher_Buttons.ActiveWidgetIndex` y la visibilidad efectiva de sus padres: el texto inferior no identifica ese último writer. Para la skin exacta, Category/Sell_Type no explican un Collapsed.

### 4.4 ButtonState/Enabled/hitability

Reflexión nativa:

```text
OPButtonBase+0x260  ButtonState
OPButtonBase+0x261  Enabled booleano
OPButtonBase+0x2a0  OnClicked delegate
OPButtonBase+0x7e0  DefaultButtonState
```

Writers:

- `0x1415afe00(button,state)` escribe `+0x260`; estado 3 es Disabled.
- `0x1415afd70(button,bool)` escribe `+0x261` y emite eventos asociados.
- En Colección, `0x14193f460` escribe ButtonState de los botones de compra `+0x310/+0x330/+0x318/+0x338`, no Equipment `+0x340`.
- `0x14191747b` escribe Equipment Disabled=3 sólo si el handler ya fue alcanzado y el SkinID final es cero. No puede explicar un click inicial que nunca llega al handler.

No se encontró en `0x141937240` un setter Equipment Enabled que permita deducir su valor runtime. Tampoco se afirma el default nativo no serializado. Por eso, si el delegate está instalado y el thunk no se ejecuta, los siguientes datos son `+0x260`, `+0x261` y visibilidad/hitability efectiva.

## 5. Click y doble click de tarjeta

`Collection_Skins_Slot` no exporta una acción Blueprint de doble click que construya equipamiento. La tarjeta almacena HeroID/SkinID y estados selected/equipped/locked; el click nativo actualiza el preview y el detalle tab 2.

La referencia global del constructor `0x1414f9260` conserva un único caller directo: `0x1419174b7`. Por tanto, un doble click de tarjeta no es una segunda serialización independiente que deba aparecer en capturas. Para producir el request tendría que terminar llegando al mismo handler Equipment.

Draft utiliza otra cadena ya validada: tarjeta draft -> `0x141891420` -> `0x1418946e0` -> `SelectHeroSkin158` -> PS91 -> `PS+0x5d4`. La V positiva draft no prueba el delegate de lobby y no se ve modificada por esta investigación.

## 6. Medición pasiva mínima

No se ejecutó instrumentación en esta tarea. La siguiente pasada debe ser sólo lectura de registros/memoria, sin llamar funciones nativas, sin escribir ProductClientData/inventario y sin automatizar UI. El usuario haría una selección manual de `1016003` y un click Equipment.

### Puntos y datos

| Punto | Momento | Datos mínimos |
|---|---|---|
| `0x141937240` | Entrada a actualización tab 2 tras elegir tarjeta; RCX=Collection_Hero | `RCX+0x284` HeroID, `+0x294` SkinID, `+0x340` Equipment, `+0x2c0` switcher; luego `Equipment+0x260`, `+0x261`, `+0x2a0..+0x2d8` |
| `0x141937b6c` | Writer Equipment; contador | Si se alcanza, marcar binding ejecutado; en esta función RSI=Collection_Hero y `RSI+0x340` es Equipment |
| `0x141919020` | Click Equipment; contador | Una entrada demuestra que el delegate llegó al thunk y que el siguiente salto es `0x1419173a0` |

Si el thunk se alcanza, añadir sólo estos marcadores ya existentes:

```text
0x14191745b  resultado HasSkin/HasHero antes del retorno false
0x14191749c  segundo HeroID local; 131b debe haber aplicado fallback si procedía
0x1419174b7  justo antes del constructor: RDX=HeroID, R8=SkinID
0x1414f9260  entrada al constructor, si hace falta separar UI de transporte
```

No hace falta volcar objetos enteros ni llamar getters. Para la primera decisión bastan contadores y el valor `Equipment+0x2a0`.

### Interpretación

1. **Binding 0, `Equipment+0x2a0 != 0x141919020`, thunk 0:** causa demostrada = tab 2 sin delegate. El candidato posterior debe reutilizar el binding nativo Equipment en la actualización tab 2, conservando objeto capturado, preview, visibilidad y HasSkin. No otro fallback HeroID.
2. **Binding ejecutado y `Equipment+0x2a0 == 0x141919020`, thunk 0:** el fallo es anterior al handler en input/ButtonState/Enabled/hitability. Leer `+0x260/+0x261` y visibilidad efectiva; no cambiar red ni HeroID.
3. **Thunk 1 y handler 1, request 0:** usar los tres marcadores del handler para identificar HasSkin/HasHero, segundo HeroID o llegada al constructor. El fallback ya está presente; no duplicarlo.
4. **Constructor 1 pero captura 0:** investigar construcción/envío después de UI, con HeroID/SkinID registrados en `0x1419174b7`.

Esta matriz distingue explícitamente click no recibido de handler que sale.

## 7. Candidato condicional, todavía sin bytes

La brecha estática justifica como candidato prioritario **garantizar el binding Equipment en tab 2 cuando la rama poseída actualiza el detalle**, reutilizando `0x141919020 -> 0x1419173a0` y su contexto original. No se proponen NOP de ButtonState, Enabled, visibilidad ni un auto-request en doble click.

La condición para implementarlo es observar `Equipment+0x2a0` ausente/distinto en la sesión. Si ya está instalado, ese candidato queda descartado y se investiga el gate de input medido. Así se evita añadir un segundo binding redundante o cambiar comportamiento de Overview.

Cualquier cambio futuro debe conservar los ocho bytes d88, los 32 de 131b y la V positiva draft.

## 8. Validación std del análisis

Una sonda Rust `std` temporal leyó virgen y activo 131b. Verificó mappings PE32+, hook/stub fallback, segundo guard, thunk y binding. También comprobó que las funciones tab 2 y Overview/binding son byte-idénticas al virgen.

Resultado:

```text
PASS active131b contains the HeroID fallback; Equipment thunk/binding and tab2 updater remain byte-identical to virgin
MODEL PASS direct tab2 without prior binding: preview=true owned_text=true EquipmentVisibility=Visible; delegate=false -> handler=0 request=0
MODEL PASS prior tab0/1 owned update installs delegate; tab2 preserves it, so static evidence alone cannot prove the runtime delegate value
MODEL PASS owned text and Equipment visibility are separate writers; Owned text is not proof of delegate/hitability
PASSIVE_MEASUREMENT_REQUIRED=binding_141937b6c thunk_141919020 handler_1419173a0
ALL_LOBBY_EQUIP_GAP_STATIC_CHECKS_PASSED
```

El modelo no afirma qué ruta ocurrió en runtime; demuestra que ambas son compatibles con la V y que el dato discriminante es el delegate.

## 9. Incidencias y límites

- Una pasada Parallel produjo dos C de getters y activó `DecompilerSwitchAnalyzer` al intentar un desensamblado adicional. Fue cancelada selectivamente tras más de ocho minutos; ese desensamblado incompleto no se usó.
- Quick estaba bloqueado; no se tocó su lock. Las lecturas posteriores usaron Scan.
- Dos intentos de desensamblado de visibilidad en Scan devolvieron sólo cabecera; no se citan como evidencia. Las conclusiones de visibilidad proceden del C ya decompilado y de los predicados/assets verificados.
- No se ejecutó la medición pasiva propuesta: requiere una sesión manual coordinada y una instrumentación nueva. Por tanto, la brecha de binding está demostrada estáticamente, pero su ocurrencia en la sesión sigue pendiente del valor `Equipment+0x2a0`.

## 10. Limpieza y handoff

Se elimina completo `server/target/agent-lobby-equip-gap`, incluidos Java/Rust temporales, EXE/PDB, assets extraídos, propiedades, decompilados y logs. El activo 131b no fue modificado.

Handoff inmediato: medir `Equipment+0x2a0` en `0x141937240` y los contadores `0x141937b6c/0x141919020`. Esa única observación decide entre binding tab 2 y gate de input; los marcadores `0x14191745b/0x14191749c/0x1419174b7` cubren el caso de handler alcanzado. No modificar servidor ni añadir otro fallback antes de esa lectura.
