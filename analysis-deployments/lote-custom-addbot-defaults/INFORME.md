# Despliegue `custom-addbot-defaults`

## Cliente

- Base/respaldo inmediato: `2340c242af49d6b0acd148c940ef8bef49ed96787efafdb78c89c2f89b5e7f11`.
- Instalado en Steam y `client-patched`: `87f4b44d58381713a27f6f6ddaaaa634ed463cdb4ca4667a39bf4548a46e42d3`.
- Respaldo: `client-patched/ParagonClient-Win64-Shipping-before-custom-bot-defaults.exe`.
- Servidor: `bc4aa069…`, sin cambios ni reinicios.

Modo reproducible: `patch_client --init-custom-bot-defaults`, exige base2340 y availability NOPs. Conserva `.oprev`, blob `.oplog`, parches previos y tamaño107014536.

## Flujo corregido

El botón vacío llamaba directamente `OnClickAddBot`; `InitBotUI_BP` sólo cambia visibilidad. Por eso serializaba héroe/posición cero. El parche intercepta únicamente ese estado tras availability y llama `SetBot` con ABI nativa. Durante el sorteo excluye temporalmente el cero añadido al inicio de la lista, restaura puntero/count y deja que el click anidado serialice una vez.

- HeroIDs posibles: `1002,1005,1006,1009,1010,1019`.
- Posiciones nativas: `1,2,4,5`.
- `rand()` nativo; sin RNG ni IDs de Rust.
- Tres hooks y tres stubs en tail `.oplog` verificado; 134 posiciones de diff.
- No acepta cero en servidor ni añade otros héroes.

## Validación

- `cargo fmt --all -- --check`, `cargo test --offline` y `cargo build --offline --bin patch_client`: PASS.
- Diff completo: 134 posiciones, todas en regiones permitidas.
- ABI/destinos verificados por Ghidra; corrección ModRM previa retirada y sustituida por este candidato.
- 32768 valores rand: sólo seis IDs reales y posiciones1/2/4/5.
- Nested click único, puntero/count restaurados, availability y caves anteriores conservados.
- Hashes instalados coinciden con el candidato.

Candidato/manifiesto: `server/target/agent-custom-addbot-defaults/`. Informe: `analysis-match-start/agent-custom-addbot-defaults/INFORME.md`.

## Prueba pendiente

1. Pulsar una vez Agregar bots: un solo request, HeroID real, posición1/2/4/5, ACK result0 y `gameWaitRoom` con bot.
2. Repetir en ambos equipos sin requests duplicados.
3. Después iniciar y separar viaje, draft, spawn, IA y combate.

Rollback: con el juego cerrado, restaurar el respaldo2340 sobre Steam/client-patched. No revertir servidor/lobby.
