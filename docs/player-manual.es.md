<!-- languages -->
[日本語](player-manual.md) | [English](player-manual.en.md) | **Español** | [简体中文](player-manual.zh-Hans.md) | [繁體中文](player-manual.zh-Hant.md) | [العربية](player-manual.ar.md) | [हिन्दी](player-manual.hi.md) | [한국어](player-manual.ko.md) | [Français](player-manual.fr.md) | [Português (Brasil)](player-manual.pt-BR.md)

# Cómo usar el lanzador de juegos

> Traducido del [original en japonés](player-manual.md). Es una traducción preliminar que no ha sido revisada por un hablante nativo. Si algo no es correcto, prevalece el original en japonés.

Esta página es común a los lanzadores de todos los círculos.

El lanzador es una aplicación que inicia sus juegos y descarga sus actualizaciones. Se crea para cada círculo (creador) y muestra los juegos de ese círculo.
Para saber cómo se juega, consulte la guía dentro de cada juego.

## Cómo abrirlo

- **mac**: abra el dmg distribuido, arrastre el lanzador a «Aplicaciones» e inícielo.
  La primera vez aparecerá «No se ha abierto» (porque la aplicación no está notarizada por Apple).
  Abra «Ajustes del Sistema» → «Privacidad y seguridad» y pulse «Abrir igualmente» cerca de la parte inferior.
  A partir de la segunda vez no aparecerá.
- **Windows**: descomprima el zip distribuido, deje los dos archivos (`xxx.exe` y `xxx.shelf-config.json`) **en la misma carpeta** y haga doble clic en el exe.
  No lo ejecute directamente desde dentro del zip (no podría leer el archivo de configuración y no se iniciaría). Si cambia el nombre del exe, cambie el del archivo de configuración al mismo nombre.

Actualización del propio lanzador: si el círculo lo ha configurado, el lanzador busca una versión nueva de sí mismo cada vez que se inicia, se actualiza automáticamente y se reinicia.
Si falla, el motivo se muestra en pantalla (puede seguir usando el lanzador).

Puede cambiar el idioma de la pantalla con «Idioma», arriba. Por defecto sigue el idioma del sistema.

## Cómo leer la pantalla

Al iniciarse, los juegos del círculo aparecen como tarjetas. Los ya instalados van arriba y los demás abajo.
«Buscar actualizaciones», arriba, vuelve a obtener la información más reciente.
Si no puede conectarse, muestra la información de la vez anterior. Si «Buscar actualizaciones» o «Reintentar» fallan, se muestra el motivo.

Arriba en cada tarjeta aparece una versión. «1.2.0 → 1.3.0» significa «su versión → la última versión», «v1.3.0» es su versión y «Última: 1.3.0» es la versión distribuida.

El estado que aparece bajo la descripción significa lo siguiente.

| Indicación | Significado | Qué puede hacer |
|---|---|---|
| ✓ Actualizado | Está instalada la última versión | «Iniciar» |
| Actualización disponible | Hay una versión más nueva | «Actualizar», «Iniciar» |
| Actualización disponible (migración) | Hay una actualización que cambia a la versión adecuada para su entorno (tipo de CPU) | «Actualizar», «Iniciar» |
| Sin actualización para este sistema | Todavía no hay una versión más nueva para su sistema operativo | «Iniciar» |
| Se necesita confirmación | Está instalado, pero no se pudo comprobar automáticamente que sea una versión original | «Iniciar» / «Seleccionar el instalador original» (más abajo) / abrir la página de compra / «Más información» |
| No se puede verificar la versión completa | Está instalada una versión que no se puede confirmar como completa, como una de prueba | abrir la página de compra / «Más información» (esta página) / «Iniciar» |
| Solo distribución en eventos | El juego solo se distribuye en eventos | – |
| No se puede comprobar | No se pudo obtener la información más reciente | «Reintentar» (y «Iniciar» si está instalado) |
| Sin información de distribución | La información más reciente no incluye este juego | «Iniciar» si está instalado |
| (nada) | Aún no está instalado | Abrir el sitio de distribución |

## Cómo actualizar

1. Pulse «Actualizar». El progreso de la descarga aparece en la tarjeta. Para detenerla, pulse «Cancelar».
2. El archivo descargado se compara con el valor registrado por el distribuidor antes de usarse. Si no coinciden, no se ejecuta.
3. Si se instala automáticamente, ha terminado. Si no, se abre el archivo descargado. Siga las instrucciones que aparezcan.

En Windows, si no aparece el instalador o aparece «Acceso denegado», puede que el software de seguridad lo haya bloqueado.
En Avast, añada la carpeta de descargas `%LOCALAPPDATA%\com.famibee.appshelf\downloads` en «Configuración» → «General» → «Excepciones» y pulse «Actualizar» de nuevo.
Al añadir la carpeta, puede aparecer una pantalla roja con el aviso «Esta excepción es demasiado amplia». No se alarme: el aviso aparece porque se especifica una carpeta completa en lugar de un archivo.
Compruebe que el nombre de la carpeta sea el mismo que el indicado arriba antes de continuar.
Las carpetas incluidas en las excepciones no se analizan, así que quítela de las excepciones cuando termine la actualización.
Registrar una excepción es decisión y responsabilidad suya. El autor del generador de lanzadores no se responsabiliza de los daños causados por registrar una excepción ni por usar el lanzador.

Cuando hay varios juegos que se pueden actualizar, «Actualizar N juegos», arriba, los actualiza uno tras otro.
Si pulsa «Actualizar» en otro juego durante una actualización, aparecerá «Esperando…» y comenzará cuando termine la anterior. También puede «Cancelar» mientras espera.

Si aparece «Error de descarga», la causa está en el distribuidor (por ejemplo, el archivo no está disponible) o es un problema de red.
Espere un momento y pulse «Actualizar» de nuevo. Si continúa, avise mediante «Informar de un problema», en la parte inferior de la pantalla.

## Cuando aparece «Se necesita confirmación»

Aparece cuando no se puede confirmar automáticamente, por su contenido, que sea una versión original, por ejemplo en versiones antiguas.
Pulse «Seleccionar el instalador original» y elija el instalador que usó al comprarlo (.dmg en mac, .exe en Windows).
Si coincide con una versión original anterior, aparecerá «Verificado. ¿Desea actualizar a la última versión?». Pulse «Actualizar» para descargar e instalar la última versión.
Si no se pudo obtener la información de la última versión, o no hay distribución para su sistema operativo, se indica.
Si no coincide, use el botón de la tienda o «Más información».

El resultado no se guarda. Si pulsa «Cancelar», vuelva a seleccionar el instalador.

## Cuando aparece «No se puede verificar la versión completa»

Está instalada una versión que no se puede confirmar como completa, como una de prueba. Obtenga la versión completa con el botón de la tienda.

## Si necesita ayuda

En la parte inferior de la pantalla aparecen el sitio oficial del círculo, dónde informar de problemas y sus datos de contacto. Envíe allí las consultas sobre los juegos y su distribución.
