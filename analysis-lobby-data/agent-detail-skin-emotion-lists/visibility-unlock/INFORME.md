# Desbloqueo local de visibilidad para Aspectos y Gesto

**Investigación.** Se cierra la seguridad de IDs y se entregan dos parches in-place independientes de seis bytes. Se conservan todos los demás filtros, ownership, inventario y creación de widgets. Los hashes son composiciones en memoria sobre `27429f3e…`; no hay despliegue ni validación visual.

## Resultado

- **Aspectos:** NOP en `0x141980ce8` elimina únicamente el descarte `IsSkinDisabled`. El getter nativo está limitado por `HeroGroupID`; ningún EditorOnly de un héroe jugable tiene producto compatible y la única colisión restante pertenece al grupo no jugable 2010. El límite superior que puede llegar a AddChild son las **186 skins no base válidas**, sin IDs inválidos.
- **Gesto:** NOP en `0x14197eb85` elimina únicamente el descarte `IsDisabled`. El array ya construido contiene únicamente filas reales de `DT_HeroEmotion`, globales o del héroe actual. Hay 58 filas: 25 globales, 33 específicas y ocho base globales. El límite superior por héroe es 25–26 candidatos.
- Se conservan Category, Display, Sell_Type, filtros global/HeroID, clases, CreateWidget, owned/banned, AddChild, HasSkin, HasEmotion e inventario.
- Variantes separadas y conjunta cambian 6/6/12 posiciones, sin cuevas, secciones nuevas, imports ni cambios de ABI.
- Karma4 no está incluido en los hashes. `karma-composition.tsv` contiene las precondiciones para aplicarlo independientemente y después componer estos rangos.

## 1. Base y alcance

Base exigida y verificada:

```text
SHA-256 27429f3eb672a090e05af23dc8647d6f65561cc97bae83f07ca67a0621c70d52
Tamaño  107014536 bytes
```

Precondiciones heredadas comprobadas:

- HasHero: `raw 0x14ebda4 = EB 0F`.
- HasSkin2NOP: `raw 0x14ec2ee = 90 90`.
- Collection heroes: `raw 0x197f19b = seis NOP`.
- Los dos filtros de visibilidad conservan sus bytes originales antes de esta fase.

Archivos creados sólo bajo `analysis-lobby-data/agent-detail-skin-emotion-lists/visibility-unlock/`. No se escribió Steam, `client-patched`, `patch_client`, producción ni documentación compartida. No se ejecutó UI, servicios ni sondas.

## 2. Seguridad de IDs: Aspectos

### 2.1 Alcance nativo por héroe

La cadena `FUN_14153c120` no es un iterador global de 441 filas:

- El nombre nativo registrado en `0x144e68470` es `GetSkinIDsFromHeroGroupID`.
- El wrapper `0x141be2d30` llama directamente `FUN_14153c120`.
- `FUN_14153c120` consulta `SkinClientData` mediante el HeroID/HeroGroupID del widget.
- `FUN_1415329b0` busca esa clave y devuelve el array asociado.

Por tanto, otro grupo sólo podría entrar si el propio array de ese HeroGroupID lo contuviera. El NOP no cambia claves, arrays ni HeroID.

### 2.2 Auditoría conservadora de las 441 filas

`audit_skin_ids.js` cruzó:

- `DT_HeroSkin`: 441 filas, 227 válidas y 214 excluidas.
- `DT_Product`: 347 filas.
- `DT_Item_Outgame`: relaciones ItemID, ItemType e ItemTypeID.

Se aplicaron los filtros nativos restantes:

```text
First:  (Category&FC)==0 && Category!=2
Display: (Category==1||Category==3)&&(Grade>=205||Sell_Type==1)
Builder: también permite Sell_Type==2
```

Resultados:

| Grupo | Resultado |
|---|---|
| 227 skins válidas | Las 186 no base tienen candidato final; las 41 bases son la skin predeterminada y quedan fuera del listado de compra por Category=None |
| 42 EditorOnly de héroes jugables | Ninguno tiene producto compatible; el lookup no nulo preservado los excluye |
| 3 EditorOnly no registrados | Ninguno tiene producto compatible |
| 169 otros grupos | Sólo 2010001 tiene una colisión de producto; pertenece al grupo 2010, no a los 41 grupos jugables |
| IDs inválidos que pueden pasar dentro de los 41 grupos | **0** |

La colisión `2010001` es una fila LaneMinion del grupo 2010 cuyo número coincide con un ItemOutgame de emoción. No puede aparecer mediante `GetSkinIDsFromHeroGroupID` para un héroe jugable. No se añadió una whitelist binaria ni se modificó el mapa para resolverla.

### 2.3 Lista y límite superior

- `skin-id-audit.tsv`: las 441 filas y cada producto candidato.
- `skin-visibility-potential.tsv`: 186 IDs no base válidos y sus productos.
- `skin-visibility-per-hero.tsv`: conteos/IDs por cada uno de los 41 héroes, incluidos EditorOnly sin producto.
- `id-safety-summary.tsv`: resumen de seguridad.

El conjunto es un límite superior estático: el mapa runtime podría tener menos entradas y CreateWidget/clase puede seguir fallando. No se afirma que 186 tarjetas aparezcan sin prueba visual. Lo cerrado es que el NOP no abre paso a EditorOnly/otros grupos dentro de los HeroGroupID jugables.

## 3. Seguridad de IDs: Gesto

El NOP está después de construir y ordenar el array temporal. No participa en la enumeración inicial:

1. Las filas proceden de `DataManager+0x1b18` y relaciones Product/ItemOutgame.
2. Sólo se agregan filas reales de `DT_HeroEmotion`.
3. Los filtros previos admiten `HeroID=0` global o `HeroID==hero actual`.
4. Los específicos de otros héroes se excluyen antes de `0x14197eb85`.
5. CreateWidget/clase, owned/banned y AddChild permanecen después del NOP.

Assets:

- 58 IDs reales únicos.
- 25 globales, disponibles potencialmente para todos los héroes.
- 33 específicos.
- Ocho base globales.
- `emotion-hero-candidates.tsv`: lista exacta global+actual y conteo por cada héroe; límite superior 25–26.

No se añaden IDs de inventario al catálogo ni se fuerza que los 58 aparezcan en cada héroe. El NOP sólo permite que candidatos reales ya compatibles continúen a los filtros posteriores.

## 4. Parches exactos

Archivo normativo: `visibility-patches.tsv`.

### Aspectos

```asm
; original
0x141980ce1  CALL 0x14153fe20       ; IsSkinDisabled, preservado
0x141980ce6  TEST AL,AL             ; preservado
0x141980ce8  0F 85 9F 01 00 00      JNZ 0x141980e8d

; propuesto
0x141980ce8  90 90 90 90 90 90      NOP x6
0x141980cee  continúa en producto/Category
```

```text
VA  0x141980ce8–0x141980cee
Raw 0x19802e8–0x19802ee
0F 85 9F 01 00 00 -> 90 90 90 90 90 90
```

### Gesto

```asm
; original
0x14197eb7e  CALL 0x14153f010       ; IsDisabled, preservado
0x14197eb83  TEST AL,AL             ; preservado
0x14197eb85  0F 85 98 02 00 00      JNZ 0x14197ee23

; propuesto
0x14197eb85  90 90 90 90 90 90      NOP x6
0x14197eb8b  continúa a CreateWidget/clase
```

```text
VA  0x14197eb85–0x14197eb8b
Raw 0x197e185–0x197e18b
0F 85 98 02 00 00 -> 90 90 90 90 90 90
```

Ambos son reemplazos in-place. No requieren cueva, sección, reubicación ni cambio de stack. Los CALL/TEST se conservan; sólo se elimina el salto de descarte.

## 5. Hashes de composición

Base para las tres variantes: `27429f3eb672a090e05af23dc8647d6f65561cc97bae83f07ca67a0621c70d52`.

| Variante | Posiciones | SHA-256 |
|---|---:|---|
| Aspectos | 6 | `02a269b31906de6a745d2d6ecad031f1379b9bf0308f556e7680ac071642aaa4` |
| Gesto | 6 | `dda40701b3bb111b63bb234e5eb012d0e848a337c5dead6295eb1598b3ce1b7a` |
| Aspectos + Gesto | 12 | `1c1543e560bb7b1fa4f82e198935e9cd20af4aab24ec0951ab1ed1afefe158bf` |

Tamaño de todas: 107014536 bytes. `candidate-hashes.tsv` contiene los rangos; `patch-diff.tsv` contiene los doce cambios byte a byte; `candidate-manifest.json` contiene precondiciones y evidencia de seguridad.

No se escribió ningún EXE candidato: los hashes proceden de buffers en memoria y comparaciones de archivo completo.

## 6. Composición con Karma4

Karma4 se integrará aparte y no toca estas funciones. Los hashes anteriores **no incluyen Karma4**.

Orden seguro para agent81/orquestador:

1. Aplicar Karma4 según su propio manifiesto.
2. Verificar que Aspectos sigue con `0F 85 9F 01 00 00` en VA `0x141980ce8` / raw `0x19802e8`.
3. Verificar que Gesto sigue con `0F 85 98 02 00 00` en VA `0x14197eb85` / raw `0x197e185`.
4. Aplicar seis NOP a cada rango deseado.
5. Rechazar la composición si cualquiera de los contextos de 16 bytes cambió.

No hay dependencia de orden, cueva o reubicación entre Karma4 y estos NOPs. El hash final con Karma4 debe calcularse después de esa composición; no se reutiliza ninguno de los tres hashes como si lo incluyera.

## 7. Validación

### Assets/IDs

```text
node scripts/audit_skin_ids.js
node scripts/build_id_lists.js
```

Comprobaron 441 filas, 347 productos, relaciones ItemOutgame y produjeron los conteos/listas citados. La auditoría inicial sin alcance de héroe marcó correctamente la colisión 2010001 como insegura; el wrapper nativo `GetSkinIDsFromHeroGroupID` cerró después que está fuera de los 41 grupos de entrada.

### Ghidra

- Once funciones de datos de skin y tres wrappers/getters decompilados `ok`.
- `ValidateVisibilityPatches`: ambos NOPs aplicados transitoriamente en memoria `readOnly`.
- `ghidra-validation.tsv`: `status=ok`.
- Se verificaron fallthrough, Category, Display/Sell_Type, CreateWidget/clase, ownership y AddChild preservados.
- HasSkin/HasEmotion e inventario no se modifican.

### Raw/diff

`build_visibility_candidates.js` comprobó:

- hash/tamaño de base y los tres parches heredados;
- contextos de 16 bytes y mapping VA/raw;
- exactamente 6/6/12 diferencias mediante comparación completa;
- ninguna diferencia fuera de los rangos;
- cabeceras/secciones sin cambios.

Incidencias de desarrollo cerradas: una ruta de repositorio con un nivel `..` de más y el orden ascendente de rangos en el diff conjunto; la pasada final produjo los hashes citados. No se ejecutó Cargo.

## 8. Límites visuales y handoff

1. No hay ejecución ni confirmación visual de estas variantes. Deben probarse tarjetas, selección, equipamiento, gestos globales/específicos y reconexión.
2. Catálogo/candidatos runtime pueden seguir vacíos por una causa anterior; el NOP no fabrica arrays ni widgets.
3. Category/Display/Sell_Type y CreateWidget/clase pueden seguir limitando entradas. Las 41 bases no se añaden como tarjetas de compra por este cambio.
4. No se escribe ProductClientData ni se declara activación oficial. Es política local universal sobre contenido real.
5. Validar con GUID existente y cuenta nueva. Los bytes no contienen GUID, IDs fijos ni estado de perfil.
6. Karma4 requiere una composición/hash posterior propia; está excluido aquí.

Artefactos para composición:

- `visibility-patches.tsv`, `aspectos-patch.hex`, `gesto-patch.hex`.
- `candidate-hashes.tsv`, `patch-diff.tsv`, `candidate-manifest.json`.
- `karma-composition.tsv`, `raw-validation.tsv`.
- `ghidra-validation.tsv`, `ghidra-disassembly.tsv`.
- Listas/auditorías de IDs y scripts reproducibles.

No se crearon proyectos temporales, sondas, EXE/PDB/DLL, estados ni servicios. No quedan tareas background ni temporales que limpiar.
