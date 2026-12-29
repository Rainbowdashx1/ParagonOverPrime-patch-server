# Despliegue `skin-selection` (draft + lobby)

## Cliente

- Base/respaldo activo: `980f29f04224becb24c7903e7b3e179d97e8db75a5e48313bb6a6d018dac2caf`.
- Respaldo existente verificado: `client-patched/ParagonClient-Win64-Shipping-before-custom-draft-skins.exe`.
- Final instalado Steam/client-patched: `131b0bd11a755248339c14ac31c2f80ef28679fb67d36293027d228cfc56972e`.
- Servidor `7b3166da…`, sin cambios/reinicios.

El juego estaba cerrado durante la instalación; hashes instalados coinciden.

## Cambios incluidos

1. Draft skins (`d88` intermedio incluido): ocho bytes en dos descartes `IsSkinDisabled`, permitiendo tarjetas base/no base reales. Conserva HeroGroupID, HeroSkinData, HasSkin/inventario, bans y click SelectHeroSkin/PS+0x5d4.
2. Lobby Equipment: hook/stub condicional que usa `Collection_Hero+0x284` sólo cuando pending HeroID es cero. Pending no cero se conserva; ambos cero siguen sin request. No modifica preview, inventario, IDs ni contrato JSON.

Diff980f→final:40 posiciones acumuladas; d88→final:32. Tamaño107014536 constante; Collection/Karma/AddBot/defaults/draft-access/cave preservados.

## Validación

`cargo fmt/test/build --bin patch_client`: PASS. Determinismo, mappings PE, diff, no solapes, base/idempotencia/flags, regresiones de modos anteriores y desensamblado Ghidra: PASS. Modelos Aurora1016/El corazón helado1016003, base1016001→equip_skin_id0, pending dirigido y negativos HeroID0/inventario ausente: PASS.

Candidatos/manifiestos: `server/target/agent-custom-draft-skins/` y `server/target/agent-lobby-skin-equip/`. Informes técnicos en `analysis-match-start/agent-custom-draft-skins/` y `analysis-lobby-data/agent-lobby-skin-equip/`.

## Prueba visual pendiente

1. Lobby Aurora→Aspectos→El corazón helado1016003→Equipment una vez. Confirmar Aspecto predeterminado, request hero1016/skin1016003 y persistencia tras reconexión.
2. Custom draft Aurora: tarjetas base/no base visibles, elegir no base y confirmar loading/modelo en partida.
3. Karma y gameplay deben conservarse; reportar cualquier regresión por separado.

Rollback: restaurar respaldo980f con el juego cerrado. No revertir servidor latch.
