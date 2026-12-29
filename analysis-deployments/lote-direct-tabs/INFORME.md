# Despliegue `direct-tabs`

Fecha: 2026-12-27, posterior al lote `catalogo-party-vsa`.

## Objetivo

Probar los candidatos directos de Vista, Aspectos y Gesto sobre el cliente triple, sin modificar el servidor ni declarar reparación visual antes de la revisión del usuario.

## Base y resultado

| Artefacto | SHA-256 |
|---|---|
| Base cliente triple | `1082d8438c04310c077ecd680bfc0b85f25cc0717d652b9604e7040df91b13d7` |
| Control intermedio triple + Aspectos/Gesto | `db08aa1f1bbc24ca7d6efbe03a2eb5c809faeb842f0f9c4cf715ebbb6b91af8b` |
| Cliente instalado `direct-tabs` | `585d9ccb699e772d67b49871a87f4f8ec9bc5820520df7964b6bdf7c434a8cee` |
| Servidor debug, sin cambios | `4e54578e7b93e5c5e8f9e5c00d3355431eba7a9e51e31c4703eb9dfb470d874a` |

Archivos instalados:

- `E:/SteamLibrary/steamapps/common/Overprime/Overprime/Binaries/Win64/ParagonClient-Win64-Shipping.exe`
- `client-patched/ParagonClient-Win64-Shipping.exe`

Respaldo del cliente triple:

- `client-patched/ParagonClient-Win64-Shipping-before-direct-tabs.exe`
- SHA `1082d8438c04310c077ecd680bfc0b85f25cc0717d652b9604e7040df91b13d7`

Candidato y manifiesto:

- `server/target/agent-direct-tabs-integration/ParagonClient-Win64-Shipping-direct-tabs.exe`
- `server/target/agent-direct-tabs-integration/candidate-direct-tabs-manifest.json`

## Cambios

- Vista directo: hook en `0x141934ec8`, stub de 256 bytes reubicado a una sección nueva `.oprev` ejecutable/lectura.
- Aspectos: selección previa al guard y reconstrucción posterior al refresco de selección.
- Gesto: selección previa al guard y reconstrucción posterior al refresco de selección.
- Se conservaron byte por byte Aspectos/Gesto del candidato `db08aa1f…`.
- No se movió ni redimensionó ninguna sección original.
- Se añadieron 11.264 bytes de alineación, `.oprev`, padding y copia del certificado; Security Directory y checksum fueron actualizados.
- No se incluye la sonda nativa.

## Validación previa

- Hash/precondiciones/idempotencia/base incorrecta/flags incompatibles comprobados.
- 515 posiciones originales modificadas, todas explicadas por cabeceras PE, hooks o stubs; resto original preservado.
- Composición Rust idéntica a una composición Node independiente.
- Ghidra importó la salida y validó `.oprev`, ocho stubs, 17 destinos Aspectos/Gesto y seis Vista.
- `cargo fmt --check`, check/test/build offline del parcheador: correctos.
- Los hashes del archivo instalado y del candidato coinciden después de copiar.

## Despliegue

Se cerró el proceso del cliente si estaba presente, se creó el respaldo triple y se copió el candidato en Steam y `client-patched`. No se lanzó Paragon ni se automatizó UI.

No se reiniciaron ni recompilaron los servicios. Permanecen los procesos del lote `catalogo-party-vsa`:

- CDN `bash-x9wojl90`.
- Login `bash-ns6p1hje`.
- Frontal `bash-5ddslpks`.
- UDP `bash-7yoyomco`.
- Ping `bash-8ay6i21b`.

## Prueba visual pendiente

1. Iniciar manualmente el cliente y comprobar que Windows/loader permite abrirlo y que el lobby sigue accesible.
2. Abrir Vista y registrar héroe, textos, stats y habilidades.
3. Abrir Aspectos y comprobar que no sean las tarjetas repetidas de diseño.
4. Abrir Gesto y comprobar lista/textos.
5. Cambiar de pestaña y héroe para revisar reconstrucción/selección manual.

## Límites y rollback

- La validación previa es estática y de formato PE; el arranque real y las pestañas no están confirmados.
- La preservación del certificado es estructural; no se afirmó validez criptográfica Authenticode.
- Si el cliente no inicia o aparece una regresión, cerrar el proceso y restaurar `client-patched/ParagonClient-Win64-Shipping-before-direct-tabs.exe` sobre el shipping de Steam. Conservar intacto `.exe.original`.
- El informe técnico de composición está en `analysis-lobby-data/agent-vista-direct-fix/composition/INFORME.md`.
