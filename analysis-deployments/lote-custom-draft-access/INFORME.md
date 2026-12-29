# Despliegue `custom-draft-access`

## Cliente

- Base/respaldo: `87f4b44d58381713a27f6f6ddaaaa634ed463cdb4ca4667a39bf4548a46e42d3`.
- Instalado Steam/client-patched: `980f29f04224becb24c7903e7b3e179d97e8db75a5e48313bb6a6d018dac2caf`.
- Respaldo: `client-patched/ParagonClient-Win64-Shipping-before-custom-draft-access.exe`.
- Servidor `7b3166da…` con latch, sin cambios.

Cambios exactos (7 bytes):

1. Grid humano `VA0x14189ccdb/raw0x189c2db`: seis NOP sobre descarte `IsHeroDisabled` antes de append. Conserva FName0, HasHero/inventario, bans/estados e iconos.
2. Bots `VA0x1416168ff/raw0x1615eff`: `75 0b -> eb 0b`; conserva HeroFName válido aunque IsHeroActivated sea false. No modifica getter global ni acepta FName0 en SetSelectedHero.

Cadena humana revisada: click→SelectHero/ready→SetSelectedHero sin otra puerta Product; bans/duplicados/equipo/lock se conservan. Collection/AddBot/defaults/cave/Karma permanecen intactos.

## Validación

`cargo fmt/test/build --bin patch_client`: PASS; 0 tests existentes. Diff exacto7, determinismo, base/idempotencia/flags y ventanas, mappings y destinos Ghidra, precondiciones y modelos grid/bot/humano: PASS. Tamaño107014536 constante.

Candidato/manifiesto: `server/target/agent-custom-draft-access/`. Informe: `analysis-match-start/agent-custom-draft-access/INFORME.md`.

## Prueba visual pendiente

1. Custom con bots y un solo Start.
2. Grid con héroes reales; elegir humano y Todo listo/lock.
3. Bots HeroName distinto de None y fases70/80/90.
4. Aspecto/Karma: observar tarjetas e iconos; no asumir que este lote cambia sus filtros.
5. JoinBattle/spawn/IA por separado.

Rollback: restaurar respaldo87f4 con el juego cerrado; no revertir servidor latch.
