# Activación automática del inicio/login de Paragon: The Overprime

## Resultado

El widget nativo de la pantalla de login es `UOP_LoginUI`. Su acción nativa de inicio es `UOP_LoginUI::TryLoginBP`, que obtiene el `UOP_PlatformManager` desde el contexto de mundo y delega en su virtual `+0x270`, `0x141a3b5d0` (`TryLogin`). La petición TCP `Protocol=login` se construye finalmente en `0x141a2d2a0` y se entrega a la capa común en `0x141a2de17`.

No se encontró en el EXE original una ruta de omisión del clic seleccionable por argumento. `ELGS_AutoLogin_Platform` es un paso dentro del flujo iniciado por `TryLogin`, no una llamada automática a `TryLoginBP`.

Se propone un parche mínimo de cinco bytes durante la construcción de `UOP_LoginUI`:

```text
offset de archivo: 0x1a1de77
VA:                0x141a1e877
original:          E8 44 B2 01 00    CALL 0x141a39ac0
destino:           E8 54 CD 01 00    CALL 0x141a3b5d0
```

El destino y los bytes están comprobados estáticamente con Ghidra sobre el original SHA256 `6b1abb00239a9f83625edf8942feaf6940dc80ee7b2aaa9f1f0933242325bde4`. El parche no se aplicó y la activación no se probó ejecutando el juego.

## 1. Widget y callback del título

### `UOP_LoginUI`

- `0x14067cc40` registra la clase usando la cadena UTF-16LE `UOP_LoginUI` de `0x144ccdaa0`.
- `0x141ae2e00` recorre once pares nombre/implementación desde `0x144ccf490`. El par de `0x144ccf530` asocia `TryLoginBP` (`0x144ccb3b0`) con `0x141aeef90`.
- La vtable de `UOP_LoginUI` comienza en `0x144ccefe0`. Su entrada `0x144ccf300` apunta a `0x141a1e7a0`, la construcción nativa examinada aquí.
- En `0x141a1e80c`, esa construcción guarda la instancia del widget en `PlatformManager+0x58`. Después escoge la ruta de UI sin login válido si `PlatformManager+0xd8==0` (`0x141a1e84b`).

El nombre del botón y el evento visual concreto del Blueprint no aparecen en el EXE. La identificación llega hasta el widget nativo `UOP_LoginUI` y su callback `TryLoginBP`; no se atribuye un nombre de botón no demostrado.

### Cadena del clic

1. El thunk UFunction `0x141aeef90` lee un objeto de contexto y, en `0x141aef000`, llama a `0x141a3bb40`.
2. `0x141a3bb40` comprueba el objeto, llama a `0x141a0b300` para obtener el `UOP_PlatformManager` y hace en `0x141a3bba4` un salto de cola por `vtable+0x270`.
3. La base de vtable es `0x144cd0440`; `0x144cd0440+0x270=0x144cd06b0`, cuyo puntero es `0x141a3b5d0`.
4. `0x141a3b5d0` conserva `RCX=PlatformManager` en `RBX`, ejecuta la comprobación de revisión `0x141a07000`, comprueba mundo y tiempo, y en `0x141a3b85b` llama a `vtable+0x278`.
5. `0x144cd06b8`, correspondiente a `vtable+0x278`, contiene `0x141a09930`. Esta función marca el paso 4, `ELGS_AutoLogin_Platform`, en `0x141a0995a`.

Por tanto, el clic no construye directamente el JSON: activa el `TryLogin` original, que mantiene sus comprobaciones y después entra en autenticación de plataforma/obtención de token.

## 2. Cadena hasta la petición login y respuesta

### Ruta original y composición con `--direct-login`

En el original, `0x141a09930` realiza el inicio de plataforma. El flujo SDK conduce posteriormente a la obtención de token en `0x141a3bef0`; `0x141a3bbb0` contiene el mensaje `UOP_PlatformManager::TryLogin_Preprocess` y llama al virtual `+0x280` cuando corresponde.

El parche ya existente `--direct-login` redirige la entrada `0x141a09930` a `0x141a3bef0`. El nuevo gancho está en `0x141a1e877`, por lo que no se solapa con ese parche ni con los ajustes de token situados dentro de `0x141a3bef0`.

### Obtención de token y envío

- `0x141a3bef0` marca el paso 5, `ELGS_Gather_Platform_Token`, en `0x141a3bf17` y obtiene el token mediante `0x141259480`.
- En `0x141a3bf9b` llama a `vtable+0x288`. La entrada `0x144cd06c8` contiene `0x141a3b970`.
- `0x141a3b970` conserva el token, actualiza el estado y consulta la conexión mediante `0x141a66960`.
  - Si no hay conexión, marca `PlatformManager+0xec=1`, selecciona el paso `0x0d` y llama a `0x141a45350` para iniciar la conexión original.
  - Si ya hay conexión, llama en `0x141a3bb12` a `0x141a2d2a0`.
- `0x141a2d2a0` construye `Protocol=login` y agrega, entre otros, `platform`, `token`, `game_version`, `machine_id`, `os_cd` y los datos comunes de plataforma. Registra `0x141a04f00` como callback.
- `0x141a2de17` entrega el objeto a `0x141a716b0`, la capa común que añade correlación y realiza el envío.
- `0x141a04f00` salta a `0x141a00ee0` para procesar la respuesta. La rama `login` continúa por `0x141a0ca40`; las rutas posteriores de front server, `enter_server` y lobby permanecen fuera del parche.

El nuevo gancho termina llamando al mismo `0x141a3b5d0` del clic, de modo que todo este flujo posterior se reutiliza.

## 3. Auto-login, temporizadores y argumentos originales

La búsqueda nueva se hizo con Ghidra sobre las cadenas del original (`argument-strings.tsv` y `ui-and-autologin-strings.tsv`):

- `ELoginStep::ELGS_AutoLogin_Platform` pertenece a `0x141a09930`, después de activar `TryLogin`.
- `Guest` se usa en `0x141a099c5` para escoger autenticación de invitado; no invoca el callback ni omite la pantalla.
- `AutoLogin failed. Not logged in or no connection.` pertenece a `0x140e1f0f0`, una rutina genérica de identidad. Esa función opera sobre la interfaz de identidad y no referencia `UOP_LoginUI`, `TryLoginBP` ni el constructor `Protocol=login`.
- `bAutoStart` y `bAutoStartCapture` no tienen relación demostrada con este flujo.
- No aparecen cadenas originales `direct-login`, `local-token`, `skip-title` o `skip-login` que seleccionen esta activación.

`0x141a3c390`, virtual `+0x2b0`, contiene comprobaciones de tiempo y lógica SDK. Los callbacks `0x141a03440` y `0x141a04130` la invocan en rutas de error/reintento y después muestran sus errores; no son llamadas a `TryLogin` ni una activación inicial de título.

Conclusión acotada: no hay una ruta original de auto-start/login sin clic demostrable en el código nativo examinado ni un argumento existente que la seleccione. Un hipotético temporizador implementado exclusivamente en Blueprint no se puede descartar desde este EXE, pero no se encontró evidencia nativa de que alimente este callback.

## 4. Parche mínimo exacto

### Sitio y bytes

| Campo | Valor |
|---|---|
| Archivo base | Original con SHA256 `6b1abb00239a9f83625edf8942feaf6940dc80ee7b2aaa9f1f0933242325bde4` |
| Offset de archivo | `0x1a1de77` |
| VA | `0x141a1e877` |
| Bytes originales | `E8 44 B2 01 00` |
| Instrucción original | `CALL 0x141a39ac0` |
| Bytes de destino | `E8 54 CD 01 00` |
| Nueva instrucción | `CALL 0x141a3b5d0` |
| Desplazamiento `rel32` | `0x1cd54` |
| Destino reconstruido | `0x141a1e877 + 5 + 0x1cd54 = 0x141a3b5d0` |

### Por qué el sitio es válido

- `0x141a1e874`: `49 8B C8`, `MOV RCX,R8`. En esta ruta `R8` es el `UOP_PlatformManager` obtenido al inicio de `0x141a1e7a0`.
- `0x141a1e877`: llamada de cinco bytes sustituida.
- `0x141a3b5d0`: el callback espera el manager en `RCX` y lo guarda en `RBX`; no necesita argumentos adicionales.
- Al volver, `0x141a1e87c` ejecuta la continuación original: `MOV RCX,RBX`, restaura la pila y salta a la construcción base.
- El sitio está dentro de `.pdata` `0x141a1e7a0-0x141a1e888`; el destino está dentro de `0x141a3b5d0-0x141a3b8de`.

La activación ocurre cuando la construcción de `UOP_LoginUI` toma la rama `PlatformManager+0xd8==0`, la misma rama de pre-login que antes llamaba a `ShowSDKWebViewNotice`.

### Efecto y límite del parche de cinco bytes

La llamada desplazada es `0x141a39ac0`, identificada por sus cadenas como `ShowSDKWebViewNotice`. Esta versión mínima sustituye esa solicitud de aviso por `TryLogin`; conserva la continuación de la construcción y todo el flujo original de login posterior. Si se exige conservar también el aviso, hace falta un trampolín que ejecute ambas llamadas; no se proporcionan bytes adicionales sin validar un espacio de código seguro.

El parche no fuerza estados ni salta las comprobaciones de `TryLogin`: revisión, mundo, temporizador, conexión y token siguen decidiendo el resultado como en un clic real.

## 5. Verificación y lo que falta

`patch-evidence/patch-proposal.tsv` y `patch-evidence/verification.tsv` contienen el resultado `static_ok`/`ok` para:

- hash del programa;
- VA y offset de archivo;
- bytes y destino original;
- bytes y destino nuevo;
- rangos `.pdata` de origen y destino;
- `MOV RCX,R8` previo;
- continuación y prólogo exactos.

Todas las funciones incluidas en los nuevos `decompiled-*/summary.tsv` terminaron con estado `ok`. Se usó `OverprimeScan.gpr` con `-noanalysis -readOnly`, referencias dirigidas, `.pdata` y desensamblado lineal; no se ejecutó autoanálisis general.

Falta para una demostración dinámica:

1. Aplicar el parche con el parcheador que decida el agente principal y ejecutar una prueba controlada.
2. Confirmar que la construcción toma la rama `PlatformManager+0xd8==0` y observar la petición `Protocol=login` sin interacción.
3. Si no aparece, determinar qué comprobación original de `0x141a3b5d0` impide continuar en ese instante; el análisis estático no convierte esas condiciones en éxito garantizado.
4. El binding visual concreto del botón y cualquier lógica exclusiva de Blueprint requieren los assets correspondientes; no se infieren aquí.

No se ejecutó el juego, no se enviaron paquetes, no se descargó contenido y no se modificaron Rust, ejecutables ni el parcheador.

## Artefactos principales

- `address-map.tsv`: mapa de la cadena y evidencia por dirección.
- `patch-evidence/`: propuesta y validación estática estricta.
- `lifecycle-disassembly.tsv`, `trylogin-tail-disassembly.tsv`, `login-chain-disassembly.tsv`: instrucciones del gancho y del flujo.
- `initial-references.tsv`, `click-references.tsv`, `preprocess-references.tsv`, `argument-references.tsv`: referencias dirigidas.
- `ui-and-autologin-strings.tsv`, `argument-strings.tsv`: cadenas decodificadas por Ghidra y hash del original.
- `decompiled-*/`: descompilaciones de apoyo.
- `scripts/FindAutoStartStrings.java`, `FindLoginStepCalls.java`, `FindVirtualCalls.java`, `ValidateAutoStartPatch.java`: reproducibilidad de las búsquedas y validación.

Comando de validación principal, ejecutado con `JAVA_HOME='C:\Program Files\Android\openjdk\jdk-21.0.13.1'`:

```text
analyzeHeadless.bat C:/Users/Pablo/overprime-revival/ghidra/scan-project OverprimeScan \
  -process ParagonClient-Win64-Shipping.exe -noanalysis -readOnly \
  -scriptPath C:/Users/Pablo/overprime-revival/analysis-auto-start/scripts \
  -postScript ValidateAutoStartPatch \
  C:/Users/Pablo/overprime-revival/analysis-auto-start/patch-evidence \
  141a1e877 141a3b5d0
```
