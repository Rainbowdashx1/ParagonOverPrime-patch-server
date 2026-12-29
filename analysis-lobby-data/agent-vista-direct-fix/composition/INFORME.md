# Composición directa Vista + Aspectos + Gesto con `.oprev`

## Resultado

**Fuente integrada y artefacto de prueba generado. Sin despliegue ni validación visual.**

Se implementó `--update-collection-direct-tabs` en `server/src/bin/patch_client.rs` y se generó:

```text
server/target/agent-direct-tabs-integration/ParagonClient-Win64-Shipping-direct-tabs.exe
SHA-256 585d9ccb699e772d67b49871a87f4f8ec9bc5820520df7964b6bdf7c434a8cee
Tamaño   107011976 bytes (0x660df88)
```

Manifiesto:

```text
server/target/agent-direct-tabs-integration/candidate-direct-tabs-manifest.json
```

El candidato contiene la base triple, A+G byte por byte y Vista256 reubicado a una nueva sección ejecutable `.oprev`. No incluye la sonda nativa.

## 1. Alcance y archivos

Modificado:

- `server/src/bin/patch_client.rs`: **Fuente**, modo selectivo y validaciones PE/rel32.
- `server/target/agent-direct-tabs-integration/ParagonClient-Win64-Shipping-direct-tabs.exe`: **Artefacto de prueba**, no instalado.
- `server/target/agent-direct-tabs-integration/candidate-direct-tabs-manifest.json`: hashes, CLI, rangos y cabeceras.
- `analysis-lobby-data/agent-vista-direct-fix/composition/`: **Investigación**, scripts, logs y verificaciones.

No se editaron otros Rust, producción, plantillas, documentos compartidos, Steam/client-patched. No se ejecutó Paragon/UI ni servicios.

## 2. Inspección PE previa

Base obligatoria: SHA `1082d8438c04310c077ecd680bfc0b85f25cc0717d652b9604e7040df91b13d7`.

La inspección local demostró:

- PE offset `0x200`, 8 secciones y optional header PE32+ de 240 bytes.
- Section table `0x308`; fin actual `0x448`.
- Primer `PointerToRawData=0x600` y `SizeOfHeaders=0x600`.
- La nueva entrada termina en `0x470`: quedan **400 bytes** antes del primer raw. Los 40 bytes de la nueva entrada estaban a cero.
- `SectionAlignment=0x1000`, `FileAlignment=0x200`.
- `SizeOfImage` original `0x68d2000`; la nueva RVA alineada es exactamente ese valor.
- Certificado Authenticode original en raw `0x6608a00`, tamaño `0x2988`/10632, terminando exactamente en el EOF original `0x660b388`.
- No existe otro overlay después de las secciones: el overlay original es ese certificado.
- El checksum del `.exe.original` coincide con el algoritmo implementado. El triple tenía checksum histórico no actualizado; el candidato final recibe checksum válido.

Evidencia: `pe-inspection.json/.tsv`, `pe-original-inspection.json`, `candidate-pe-inspection.json/.tsv`.

## 3. Nueva sección `.oprev`

No se movió ni redimensionó ninguna sección existente. Todos sus RVA, raw offsets y tamaños se verificaron iguales.

| Campo | Valor |
|---|---:|
| Nombre | `.oprev` |
| Header | raw `0x448`, 40 bytes |
| Characteristics | `0x60000020`: CODE / EXECUTE / READ |
| RVA | `0x68d2000` |
| VA inicial / Vista | `0x1468d2000` |
| VirtualSize | `0x100` / 256 |
| PointerToRawData | `0x660b400` |
| SizeOfRawData | `0x200` / 512 |
| SizeOfImage nuevo | `0x68d3000` |
| SizeOfCode nuevo | `0x44b6800` |
| Número de secciones | 9 |

Datos añadidos:

1. `0x660b388–0x660b400`: 120 bytes cero de alineación.
2. `0x660b400–0x660b500`: Vista256.
3. `0x660b500–0x660b600`: 256 bytes cero de padding raw.
4. `0x660b600–0x660df88`: copia exacta del certificado original.

Total añadido: 11264 bytes.

### Certificado y checksum

El certificado original permanece byte por byte en su offset inicial. Para mantener una estructura de certificado terminal, se copia al nuevo EOF y el Security Directory apunta a `0x660b600`, con tamaño inalterado. No se movió ningún dato original.

Esto preserva estructura y bytes; **no constituye validación criptográfica Authenticode**. La firma de un cliente parcheado no se declara válida. `authenticode_signature_validated=false` en el manifiesto.

Checksum final: `0x66197f6`; el inspector independiente confirma `checksumMatches=true`.

## 4. Vista reubicado

Hook en la entrada de Vista:

```text
VA 0x141934ec8 / raw 0x19344c8
E9 33 D1 F9 04 90
JMP 0x1468d2000 + NOP
```

El stub conserva 256 bytes y su lógica/ABI. Se recalcularon:

- calls `0x1414ddc50`, `0x14194ef00`, `0x141501e00`, `0x14197f7e0`;
- todas las ramas internas;
- same-tab `0x141935133`;
- different-tab `0x141934ece`;
- hook `JMP` a `.oprev`.

También se verificaron `MOV EAX,[RSP+0x20]`, `ADD RSP,0x40` y `CMP EAX,ESI`. SHA-256 del stub reubicado:

```text
29a5f9a2feaad6c0df3fd6aee24c444ccf942376cc0dbed375047f919ec9e2c1
```

Archivos: `vista-relocated-stub.hex`, `ghidra-output-disassembly.tsv`.

## 5. A+G preservados

Los stubs/hook A+G permanecen en las ubicaciones de agent92 y coinciden byte por byte con sus candidatos. Como control intermedio, antes de añadir Vista/cabeceras se exige:

```text
Aspectos+Gesto SHA-256 db08aa1f1bbc24ca7d6efbe03a2eb5c809faeb842f0f9c4cf715ebbb6b91af8b
487 posiciones cambiadas
```

El modo Rust verifica 17 destinos A+G, incluidos hooks, calls y continuaciones. Ghidra repite esos 17 controles sobre la salida importada.

## 6. Modo selectivo y seguridad de escritura

CLI generado:

```text
patch_client --input E:/SteamLibrary/steamapps/common/Overprime/Overprime/Binaries/Win64/ParagonClient-Win64-Shipping.exe --output C:/Users/Pablo/overprime-revival/server/target/agent-direct-tabs-integration/ParagonClient-Win64-Shipping-direct-tabs.exe --update-collection-direct-tabs
```

El modo:

- exige exactamente el SHA triple;
- rechaza input==output;
- rechaza cualquier otro flag de parche, CDN/GUID/Guest/login/auto-start/lifecycle/onboarding;
- detecta la salida ya aplicada y rechaza una actualización idempotente silenciosa;
- exige bytes originales y cuevas A+G/Vista;
- exige espacio real y cero en section table;
- exige alineaciones/certificado/overlay conocidos;
- añade exactamente una sección `.oprev`;
- conserva offsets de secciones existentes y overlay original;
- verifica rel32 A+G y Vista, EAX y continuaciones;
- verifica A+G intermedio, diff completo, certificado y checksum antes de escribir;
- exige SHA final `585d9ccb…` antes de `fs::write`.

No reescribe CDN, GUID, Guest, login, auto-start ni otros bytes.

## 7. Diff completo

En el prefijo del archivo original cambian **515 posiciones**:

- 487 A+G;
- 6 del hook Vista;
- 22 en cabeceras PE: NumberOfSections, SizeOfCode, SizeOfImage, CheckSum, SecurityDirectoryOffset y nueva entrada de 40 bytes.

Los rangos exactos están en el manifiesto. Fuera de esos rangos, todos los bytes originales se conservan. Los 11264 bytes añadidos se explican por alineación, sección/padding y copia del certificado.

Una composición Node independiente generó el mismo buffer en memoria; el EXE producido por Rust es **byte idéntico** a ese buffer.

## 8. Validación Ghidra de la salida

Se importó el **candidato real** en un proyecto temporal bajo el target permitido, sin autoanálisis. Después se abrió `-noanalysis -readOnly` para validar:

- `.oprev` en `0x1468d2000`;
- bloque de 4096 bytes mapeados, execute/read/initialized;
- ocho vectores completos: selección, lifecycle, onboarding, dos Aspectos, dos Gesto y Vista;
- 17 destinos A+G;
- seis destinos Vista;
- restauración EAX y ambas continuaciones;
- hook Vista y NOP.

Resultado `ghidra-output-summary.tsv`:

```text
status=ok; candidate imported without auto-analysis; read-only validation
vectors_verified=8
```

El import PE terminó `Import succeeded`; los cambios transientes posteriores se descartaron.

## 9. Rechazos y Cargo

`rejection-tests.tsv`:

- base incorrecta: PASS;
- idempotencia: PASS;
- CDN incompatible: PASS;
- onboarding incompatible: PASS;
- input==output: PASS;
- candidato inalterado tras los rechazos: PASS.

Ningún rechazo creó su archivo de salida.

Validación final offline, con target aislado:

```text
rustfmt --edition 2024 --check src/bin/patch_client.rs
cargo fmt --check
cargo check --offline --bin patch_client --target-dir target/agent-direct-tabs-integration/cargo-target
cargo test --offline --bin patch_client --target-dir target/agent-direct-tabs-integration/cargo-target
cargo build --offline --bin patch_client --target-dir target/agent-direct-tabs-integration/cargo-target
```

Todos pasaron. `cargo test` ejecutó el binario de tests con 0 pruebas unitarias; los cinco rechazos CLI anteriores cubren el comportamiento nuevo. Log: `cargo-validation.log`.

Incidencias de desarrollo corregidas antes del resultado final: un nombre de campo del inspector Node, una lectura NumberOfSections de 32 bits en vez de 16, una ruta inicial de rustfmt y la creación del directorio temporal de importación Ghidra. Las pasadas finales no contienen errores.

## 10. Hashes de entrega

```text
Base triple     1082d8438c04310c077ecd680bfc0b85f25cc0717d652b9604e7040df91b13d7
A+G control     db08aa1f1bbc24ca7d6efbe03a2eb5c809faeb842f0f9c4cf715ebbb6b91af8b
Candidato final 585d9ccb699e772d67b49871a87f4f8ec9bc5820520df7964b6bdf7c434a8cee
patch_client.rs 954c3e599e9bd3172b1eafbb1383f099c2a388884b17c237e1c66dac943cfc70
```

## 11. Límites y handoff

1. El candidato no está desplegado y no hay confirmación **Visual**.
2. No se ejecutó el cliente: el parseo PE/import Ghidra y desensamblado no sustituyen la prueba del loader/runtime.
3. Authenticode se conserva estructuralmente; no se afirma validez criptográfica.
4. La sonda nativa no está incluida. `.oprev` contiene Vista y padding raw, sin stubs de sonda.
5. El orquestador debe desplegar en transacción desde este candidato exacto y conservar respaldos. La prueba manual debe cubrir Vista/Aspectos/Gesto inicial, cambio de pestañas, selección manual y reapertura.
6. Para una futura sonda en `.oprev` hace falta una composición nueva con sus propios rel32, tamaños, hash y validación; no se reservó contenido ejecutable adicional en esta entrega.

## 12. Limpieza

Se eliminan `cargo-target` y `ghidra-temp` después de las validaciones. En `server/target/agent-direct-tabs-integration/` sólo permanecen el EXE candidato y su manifiesto. No se crearon servicios, procesos persistentes, DLL o sondas. Los logs y scripts reproducibles permanecen en el directorio de análisis.
