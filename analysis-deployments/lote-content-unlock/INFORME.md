# Despliegue `content-unlock`

## Corte

- Cliente base: `27429f3eb672a090e05af23dc8647d6f65561cc97bae83f07ca67a0621c70d52`.
- Cliente instalado: `4dca7d970a8cdf446784beec2e6a8bc7e0722833310d460e45c267df1044bc27`.
- Respaldo: `client-patched/ParagonClient-Win64-Shipping-before-content-unlock.exe`, SHA `27429f3e…`.
- Servidor activo: `b4506c14…`, Custom standalone habilitado, sin reinicios para este parche.

El primer intento quedó pendiente porque el juego elevado no podía cerrarse. No se reemplazó ningún archivo en ese intento. Tras el cierre manual del usuario se verificó el respaldo y se instaló el candidato correctamente.

## Contenido

Política local universal para cualquier GUID nuevo/antiguo:

- Héroes: población y posesión mediante inventario real.
- Skins: `HasSkin` llega a la búsqueda exacta de `skin_info`.
- Aspectos: se omite el descarte primario por disabled, conservando HeroGroupID, Category, Display, Sell_Type y clases.
- Gesto: se omite el descarte disabled, conservando filas globales/específicas y owned/banned.
- Karma: 15 IDs reales de `DT_Spell`; se omite el requisito de nivel comunitario en Colección/draft/PC159, conservando ID, posición y espectador.

Cambios nuevos respecto27429: Karma4 + visibilidad12 = 16 posiciones. Respecto8c82: 19 posiciones de ownership/Karma/visibilidad, además de los seis NOP de población ya presentes en esa base.

## Validación previa

- Ghidra sobre salida real: filtros/lookups/AddChild y todos los parches anteriores preservados.
- Aspectos: 41 grupos de héroe, catálogo227, 186 no base potenciales +41 bases implícitas; cero EditorOnly con productos o grupos inválidos.
- Gesto: 58 filas reales, 25 globales y33 específicas; compatibilidad HeroID0/actual.
- Cargo fmt/check/test/build offline: correctos.
- Hash instalado coincide con el candidato.

Candidato/manifiesto: `server/target/agent-content-unlock/`. Informe técnico: `analysis-lobby-data/agent-content-unlock/INFORME.md`.

## Prueba visual pendiente

1. Héroes: poseídos y seleccionables.
2. Detalle → Aspectos: skins visibles, poseídas y equipables.
3. Gesto: entradas compatibles visibles y equipables.
4. Colección → Karma: 15 entradas desbloqueadas; selección si la UI la permite.
5. Custom standalone: sala con bot enemigo y prueba de viaje/spawn/IA/combate.

La selección Karma dedicada PC159/PS79 quedó integrada después en fuente Rust, pero ese build todavía no está desplegado. Iconos, equipamiento, PS79/PS80 y efectos requieren validación propia.

Rollback: cerrar el juego y restaurar `client-patched/ParagonClient-Win64-Shipping-before-content-unlock.exe` sobre Steam.
