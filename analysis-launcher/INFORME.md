# Ruta de lanzamiento del cliente Steam

## Resultado

La ruta normal de Steam ejecuta `Overprime/Binaries/Win64/ParagonClient-Win64-Shipping.exe`. Es el archivo que contiene el parche triple SHA-256 `1082d8438c04310c077ecd680bfc0b85f25cc0717d652b9604e7040df91b13d7`.

Las variantes `ParagonClient-Win64-Shipping-auto.exe` y `ParagonClient-Win64-Shipping-multi.exe` no aparecen en la cadena de lanzamiento analizada. No explican el fallo visual cuando el usuario entra mediante el acceso Steam `steam://rungameid/1531430`.

## Evidencia

- Acceso del usuario: `C:/Users/Pablo/Desktop/Paragon The Overprime.url`, URL `steam://rungameid/1531430`.
- `appmanifest_1531430.acf`: installdir `Overprime`, estado instalado y `LastPlayed` actualizado.
- Launcher analizado: `ParagonClient.exe`, SHA-256 `cea5a2f834162abfbfd80aeb955d8200d04a955bc1fe3b503be9c4033ac46a73`.
- `decompile-140005d90.c:171-179`: obtiene la ruta del launcher y construye `Overprime\Binaries\Win64\ParagonClient-Win64-Shipping.exe`.
- `decompile-140005d90.c:203-205`: canonicaliza la ruta de ese ejecutable.
- `decompile-140005d90.c:248-250`: entrega esa ruta a `ShellExecuteExW` como `lpFile`.
- `launcher-strings.tsv`: contiene el shipping estándar; no contiene nombres de las variantes auto/multi.

## Hashes comprobados

| Archivo | SHA-256 |
|---|---|
| `ParagonClient-Win64-Shipping.exe` | `1082d8438c04310c077ecd680bfc0b85f25cc0717d652b9604e7040df91b13d7` |
| `ParagonClient-Win64-Shipping-auto.exe` | `ad9026f8de3f62990b9643854b131f0189bd7f72f529362164f0cc943243eb17` |
| `ParagonClient-Win64-Shipping-multi.exe` | `7a18196c871c1d245ca2aa5270ca2753a03e1156d68890b02c32ceddc34a93f7` |

## Alcance

Esta comprobación cierra la ruta estándar del lanzador. No sustituye la sonda de ejecución nativa pendiente para determinar si los hooks de colección llegan a ejecutarse y qué valores contienen los widgets. No se modificó ningún ejecutable, proceso o configuración.
