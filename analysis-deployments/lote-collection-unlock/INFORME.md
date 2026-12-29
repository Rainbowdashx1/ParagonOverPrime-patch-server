# Despliegue `collection-unlock`

## Corte

- Base cliente: `52adeea141cee11a099ac10994e647dd34b0bd397fe4b72ec6e83bd6873782c4`.
- Cliente instalado: `8c82db7bbe592ef4010619da9683b377eddd4bf4dd1c42ab2768ff6853d8c154`.
- Respaldo: `client-patched/ParagonClient-Win64-Shipping-before-collection-unlock.exe`, SHA `52adeea1…`.
- Servidor: `b4506c14…`, Custom standalone activo, sin reinicios para este parche.

## Cambio

Política local explícita para desbloquear la colección. En `FUN_14197f830`, el JNZ de `0x14197fb9b` descartaba un héroe cuando `IsHeroDisabled` devolvía true.

Se sustituyeron exactamente seis bytes en raw `0x197f19b..0x197f1a0`:

```text
0f 85 8a 01 00 00 -> 90 90 90 90 90 90
```

El flujo continúa siempre en `0x14197fba1` después del CALL y TEST. Se conservan overview, roles, Category, Sell_Type, bans, `ProductClientData`, `.oprev`, `.oplog`, stubs y todos los demás bytes. No se afirma activación oficial ni se modifica JSON.

## Validación

- Exactamente seis diferencias y mismo tamaño de archivo.
- Ghidra sobre la salida real: seis NOP y fallthrough a `0x14197fba1` para cualquier AL.
- Base incorrecta, idempotencia, input==output y flags incompatibles: rechazados.
- rustfmt/Cargo check/test/build offline: correctos.
- Hash del cliente instalado coincide con el candidato.

Candidato/manifiesto: `server/target/agent-collection-unlock/`. Informe técnico: `analysis-lobby-data/agent-collection-unlock/INFORME.md`.


## Resultado visual posterior

El usuario confirmó que con `8c82db7b…` los héroes ya se muestran en Colección. El parche de población cumplió ese objetivo. La compra/posesión sigue bloqueada: la UI pide comprar los héroes y el usuario requiere todos los héroes y skins desbloqueados para cualquier cuenta. Los nuevos trabajos de ownership no modifican el resultado positivo de población ni simulan compras oficiales.


1. Abrir Héroes/Colección y comprobar Vista, Aspectos, Gesto y Maestría.
2. Confirmar si aparecen los héroes reales y si el helper del primer slot deja de devolver cero.
3. Si funciona, probar selección manual y después Custom standalone con un bot enemigo.

La traza anterior quedó archivada para que la próxima `probe.bin` sea una sesión limpia. El resultado sigue siendo candidato hasta confirmación del usuario.

## Rollback

Cerrar el cliente y restaurar `client-patched/ParagonClient-Win64-Shipping-before-collection-unlock.exe` sobre el shipping de Steam para volver a `52adeea1…`.
