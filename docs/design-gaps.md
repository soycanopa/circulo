# Círculo — Qué falta en el diseño para llegar a 2.0.0

Revisión del diseño aprobado en `soycanopa/circulo`, rama `main`, commit `bf263e4` (27 dic 2026), frente a las 208 releases de [implement.md](implement.md) y [releases.md](releases.md). Incluye las 5 releases agregadas al aprobar el plan para funciones que ya estaban diseñadas. Se revisaron los archivos Elyx, sus descripciones y `docs/redesign.md`; no se renderizaron las pantallas.

El rediseño de lo que ya existe y las series de workspaces, bots y extensiones están, en general, bien cubiertos. Los huecos principales antes de la 1.0 son los worktrees por sesión, los conflictos, el plan compartido, la recuperación tras una caída y la memoria. Después de la 1.0 faltan casi todas las tareas programadas, las funciones nuevas de sesiones, la memoria avanzada, otras plataformas y el acceso remoto.

## Resumen

Conteo por release: cada release se clasifica una sola vez.

| Cobertura | Hasta 1.0.0 | Después de 1.0.0 | Total |
|---|---:|---:|---:|
| Diseñado | 39 | 29 | 68 |
| Parcial | 19 | 12 | 31 |
| Falta | 6 | 37 | 43 |
| Sin interfaz propia | 39 | 27 | 66 |
| **Total** | **103** | **105** | **208** |

De las 208 releases, **142 tienen interfaz propia o modifican una**: 68 están diseñadas, 31 tienen cobertura parcial y 43 no tienen diseño. Las otras 66 son trabajo interno, adaptadores que reutilizan la conversación existente, pruebas, revisiones o documentación.

La lista para dibujar agrupa las necesidades en **76 tableros**: **28 antes de la 1.0** (6 nuevos y 22 ajustes) y **48 entre la 1.0 y la 2.0** (37 nuevos y 11 ajustes). Incluye tableros transversales. Los estados sugeridos son una propuesta para completar cada flujo.

## Prioridades antes de la 1.0

1. **0.7–0.8:** completar el selector y la conexión con los cinco agentes.
2. **0.9.9:** redibujar el menú `@`. Conviene preparar en el mismo tablero la sección de bots que entra en **1.2.6**.
3. **0.10.4–0.10.7:** sesiones en worktrees, conflictos entre sesiones y limpieza.
4. **0.11–0.12:** preguntas de agentes hijos, límites de orquestación, fallos de integración y plan compartido.
5. **0.13:** turno interrumpido con **Reanudar** o **Dejar así**, y controles básicos de memoria.

## Lista para diseñar en Elyx

**Nuevo** = no hay diseño de esa función. **Ajuste** = existe una base y faltan estados o variantes. Usar los tokens de ambos temas y revisar la ventana angosta cuando el diseño ocupe la ventana principal o un panel.

### Antes de la 1.0.0


#### Serie 0.5 — Rediseño: base visual, ventana, sidebar y conversación

- [ ] **Matemáticas en línea — chip** — Ajuste. Release: `0.5.8`.
  - Estados: Chip dentro de un párrafo mientras la fórmula todavía se muestra como código; fórmula larga en una línea angosta. `formatting.elyx` y `blocks/turn.elyx` muestran matemáticas solo en bloque.
- [ ] **Ventana principal en versiones intermedias** — Ajuste. Release: `0.5.4`, `0.6.9`.
  - Estados: Variantes sin las secciones que aún no existen: sin workspaces ni bots (0.5–1.0), y con workspaces sin bots (1.1). Mostrar los botones de paneles solo cuando su función exista o dejarlos desactivados con una explicación. Variante transversal.

#### Serie 0.6 — Rediseño: composer, tarjetas, estados de ventana y sistema

- [ ] **Ventana mínima y tema claro** — Ajuste. Release: `0.6.6`, `0.14.2`.
  - Estados: Paneles de Cambios y Archivos ocupando la conversación a 760 × 640; terminal con panel lateral. `light.elyx` es una muestra; revisar con los tokens claros los menús `/` y `@`, worktrees, orquestación, perfil, bots y extensiones, y dibujar solo los casos que necesiten ajustes.
- [ ] **Variante sólida para el Mac Intel** — Ajuste. Release: `0.6.9`, `0.14.5`.
  - Estados: Reutilizar `solid.elyx` si la prueba de translucidez falla en el MacBook Intel. No hace falta un diseño distinto por arquitectura: la misma app universal sirve para Apple silicon e Intel.

#### Serie 0.7 — Varios proveedores por sesión y Claude Code

- [ ] **Selector de agentes y modelos completos** — Ajuste. Release: `0.7.3`.
  - Estados: Pestañas para OpenCode, Codex y Claude Code, y desde 0.8 para Antigravity y Muse Code. Distinguir el agente (por ejemplo, Claude Code) de un modelo servido mediante OpenCode: el diseño actual mezcla nombres como DeepSeek, Claude, Gemini y OpenCode. Estados: no instalado, sin sesión, cargando modelos y sin resultados. Íconos de los agentes que faltan o ícono genérico.

#### Serie 0.8 — Antigravity, Muse Code y primer inicio

- [ ] **Conectar los cinco agentes** — Ajuste. Release: `0.8.6`.
  - Estados: Lista con los cinco agentes: instalado con sesión, instalado sin sesión y no instalado; inicio de sesión cancelado o fallido. Ya existen instalación, fallo de instalación y espera de inicio de sesión para OpenCode y Claude Code.
- [ ] **Ajustes — Proveedores completos** — Ajuste. Release: `0.8.8`.
  - Estados: Lista de Proveedores con los cinco agentes y detalle de un proveedor no instalado o con error. Base: `settings-all.elyx` y `settings-details.elyx`.

#### Serie 0.9 — Chats, adjuntos, cola, búsqueda y comandos

- [ ] **Adjuntos — carga y modelos sin imágenes** — Ajuste. Release: `0.9.4`.
  - Estados: Adjunto subiendo; carga fallida con reintento; archivo demasiado grande o más de 8 archivos; aviso cuando el modelo no puede ver imágenes. El archivo no compatible ya está dibujado; el aviso del modelo sin imágenes está descrito en el texto de la pantalla, pero no encontré su variante.
- [ ] **Composer — Detener y enviar** — Ajuste. Release: `0.9.6`.
  - Estados: Botón alternativo cuando el agente no admite redirección nativa, con explicación al pasar el cursor; mensaje enviado después de detener el turno.
- [ ] **Búsqueda — sin resultados** — Ajuste. Release: `0.9.7`.
  - Estados: `⌘F` con 0 coincidencias y paleta `⌘K` sin resultados.
- [ ] **Menú @ — agentes y modelos** — Ajuste. Release: `0.9.9`.
  - Estados: Secciones agrupadas **Agentes y modelos**, **Archivos** y **Chats**; navegación por teclado y sin resultados. Definir cómo se ve etiquetar un agente en 0.9.9, cuando la segunda opinión todavía no existe (1.6.0). El orden exacto y lo que aparece al escribir solo `@` siguen pendientes. En el mismo tablero, dibujar `/` para 0.9.9 con los comandos del agente y las skills locales.

#### Serie 0.10 — Cambios, panel lateral, worktrees y terminal

- [ ] **Nueva sesión en un worktree** — Nuevo. Release: `0.10.4`.
  - Estados: Elegir entre la carpeta del proyecto y un worktree nuevo; creando; error al crear o preparar; proyecto fuera de Git con la opción desactivada y su razón. Indicador del worktree en la cabecera y la sidebar.
- [ ] **Aviso de conflicto entre sesiones** — Nuevo. Release: `0.10.5`.
  - Estados: Dos sesiones editando la misma carpeta; rewind que afectaría a otra sesión, con sesiones y archivos afectados; cancelar o continuar.
- [ ] **Limpieza de worktrees** — Nuevo. Release: `0.10.7`.
  - Estados: Lista por proyecto con espacio usado; limpiar los integrados; conservar los que tienen cambios sin integrar; lista vacía y error al borrar.
- [ ] **Terminal — búsqueda y cierre** — Ajuste. Release: `0.10.9`.
  - Estados: Búsqueda en el historial con y sin coincidencias; shell terminada con opción de abrir otra; cerrar una pestaña con un proceso activo; terminal en ventana angosta.

#### Serie 0.11 — MCP local y orquestación de solo lectura

- [ ] **Orquestación — límites alcanzados** — Ajuste. Release: `0.11.5`.
  - Estados: Aviso al llegar al máximo de agentes simultáneos, al gasto máximo o a la profundidad permitida; cambiar el límite o seguir sin más agentes.
- [ ] **Preguntas y permisos de agentes hijos** — Ajuste. Release: `0.11.7`.
  - Estados: Tarjeta en el chat principal que identifica al hijo, su rol y su modelo; varias pendientes; ya respondida desde el chat del hijo. La píldora indica que un hijo necesita respuesta, pero no muestra esa tarjeta.
- [ ] **Píldora — subagentes propios del agente** — Ajuste. Release: `0.11.8`.
  - Estados: Fila sin rol ni modelo para los subagentes que trae el propio agente, junto a los que crea Círculo. Está descrito en `docs/redesign.md`; no encontré la variante dibujada.

#### Serie 0.12 — Orquestación con edición, plan compartido, límites y continuidad

- [ ] **Integración — pruebas fallidas** — Ajuste. Release: `0.12.2`.
  - Estados: Comprobación fallida en la prueba conjunta, con el resultado y las salidas: pedir cambios, dejar un agente fuera o reintentar.
- [ ] **Integración — carpeta cambiada** — Ajuste. Release: `0.12.6`.
  - Estados: Aviso de que la carpeta cambió; nueva prueba en curso; nueva propuesta para revisar; conflicto que impide integrar sin sobrescribir. «Ahora no» ya está dibujado en `followups.elyx`.
- [ ] **Panel lateral — Plan compartido** — Nuevo. Release: `0.12.7`.
  - Estados: Pestaña junto a Cambios y Archivos con el plan en Markdown; vacío; tareas pendientes y hechas; tarea actualizada por otro agente; ventana angosta.

#### Serie 0.13 — Continuidad, sistema, memoria y cierre técnico

- [ ] **Cerrar la ventana con agentes activos** — Ajuste. Release: `0.13.0`.
  - Estados: Aviso opcional la primera vez que se cierra la ventana; confirmar salir de Círculo con agentes trabajando y explicar que también se detienen. Ajustes tiene la opción de preguntar antes de salir, pero no encontré el diálogo. Depende de confirmar el comportamiento al cerrar la ventana.
- [ ] **Turno interrumpido — Reanudar o Dejar así** — Nuevo. Release: `0.13.1`.
  - Estados: Marca de turno interrumpido en la conversación y la sidebar; tarjeta con los cambios guardados en el checkpoint; **Reanudar** y **Dejar así**; varios turnos interrumpidos; fallo al reanudar. Nunca reanudar solo.
- [ ] **Notificaciones — permiso del sistema** — Ajuste. Release: `0.13.2`.
  - Estados: Primera solicitud y estado en Ajustes cuando macOS bloquea las notificaciones, con acceso a los ajustes del sistema. Los tipos de notificación y el Dock ya están dibujados.
- [ ] **Memoria dentro de la conversación** — Nuevo. Release: `0.13.8`.
  - Estados: Indicador discreto del índice de memoria que recibe el agente al iniciar o después de compactar; filas para buscar y guardar memoria; enlace al turno de origen. Existe la fila genérica de herramientas, que se puede reutilizar.
- [ ] **Ajustes — Memoria por proyecto** — Ajuste. Release: `0.13.9`.
  - Estados: Interruptor activado y desactivado; aviso cuando la memoria falla y el agente sigue trabajando; secreto oculto; aviso al rebobinar o borrar un chat de que sus recuerdos quedarán reemplazados. El panel completo llega en 1.7.3.

#### Serie 0.14 — Cierre de la 1.0.0

- [ ] **Aviso de versión nueva** — Ajuste. Release: `0.14.6`, `0.14.7`.
  - Estados: Buscando actualización; al día; versión nueva disponible con notas; esperando a que terminen los turnos; instalando; error. Acerca de ya muestra la versión y «Check for updates».
- [ ] **Acerca de — licencias** — Ajuste. Release: `0.14.5`, `0.14.10`.
  - Estados: Agregar la atribución MIT de Etch junto a los créditos existentes de íconos y proveedores.

### Después de la 1.0.0 y antes de la 2.0.0


#### Serie 1.1 — Workspaces

- [ ] **Búsqueda y avisos entre workspaces** — Ajuste. Release: `1.1.6`.
  - Estados: Resultados de `⌘K` con el nombre del workspace y el actual primero; notificación que indique el workspace de origen. Está descrito en `docs/redesign.md`, pero no encontré esas variantes dibujadas.
- [ ] **Workspaces — alcance del plan y la memoria** — Nuevo. Release: `1.1.8`.
  - Estados: Indicador del alcance por proyecto o por workspace, y qué pasa al mover un proyecto. Esperar la decisión pendiente sobre el alcance.

#### Serie 1.2 — Base de los bots

- [ ] **Menú @ — sección Bots** — Ajuste. Release: `1.2.6`, `1.4.9`.
  - Estados: Pasar los bots a `@` en `bot-mention.elyx`, `blocks/command.elyx` y `blocks/bot.elyx`, donde el formulario dice «You call it in a chat» con `/Reviewer`. Mostrar solo los bots que pueden leer el chat, chip `@bot` y respuesta del bot. La posición de la sección está pendiente. Decidir cómo queda `/` en 1.4.9, porque esa tarea todavía incluye bots.

#### Serie 1.3 — Bots por workspace y trabajo en segundo plano

- [ ] **Tareas programadas** — Nuevo. Release: `1.3.5`.
  - Estados: Lista vacía y con tareas; crear y editar con proyecto, agente, modelo, prompt y horario; activa, pausada y confirmación de borrado. Los horarios de bots existentes (`blocks/bot.elyx`) sirven como referencia.
- [ ] **Horario en lenguaje natural** — Nuevo. Release: `1.3.6`.
  - Estados: Escribir «cada día hábil a las 9»; vista previa del horario interpretado y próximas ejecuciones; frase ambigua o no reconocida.
- [ ] **Despertar el Mac** — Nuevo. Release: `1.3.7`.
  - Estados: Opción de despertar el Mac; permiso solicitado, permitido y denegado; no disponible. Depende de verificar el mecanismo de macOS.
- [ ] **Historial de ejecuciones programadas** — Nuevo. Release: `1.3.8`.
  - Estados: En curso, terminada, fallida, omitida y atrasada porque el Mac dormía; enlace a la sesión de cada ejecución.

#### Serie 1.4 — Skills, servidores MCP y plugins

- [ ] **Extensiones — errores de búsqueda e instalación** — Ajuste. Release: `1.4.3`.
  - Estados: Sin resultados; registro o GitHub sin conexión; instalación fallida; confirmar desinstalación. Aplica también a MCP y plugins de la misma serie.
- [ ] **MCP — autorización manual y fallida** — Ajuste. Release: `1.4.6`.
  - Estados: Campo para escribir el ID de cliente OAuth, descrito en `docs/redesign.md`; autorización rechazada. La espera en el navegador y la sesión vencida ya existen.

#### Serie 1.5 — Perfil y estadísticas

- [ ] **Perfil — vacío y datos incompletos** — Ajuste. Release: `1.5.2`, `1.5.4`.
  - Estados: Perfil sin actividad y agente que no informa uso: mostrar turnos y explicarlo.
- [ ] **Perfil — chats de un día** — Ajuste. Release: `1.5.3`.
  - Estados: Lista de chats del día o del proyecto elegido. El tooltip del día ya existe y el clic está descrito.
- [ ] **Perfil — recortar foto** — Ajuste. Release: `1.5.5`.
  - Estados: Diálogo para recortar la foto; imagen no válida; cancelar. El editor con «Choose a photo…» ya existe.
- [ ] **Perfil — imagen para compartir** — Ajuste. Release: `1.5.6`.
  - Estados: Vista previa de la imagen, sin nombres de proyectos, y confirmación de copia.

#### Serie 1.6 — Sesiones: segunda opinión, vista general e importación

- [ ] **Segunda opinión con @** — Nuevo. Release: `1.6.0`.
  - Estados: Mensaje con el agente o modelo etiquetado; esperando; respuesta en el mismo chat identificada como de ese agente y de solo lectura; varias opiniones; agente no disponible, error y detener.
- [ ] **Preguntas al margen y bifurcación** — Nuevo. Release: `1.6.1`.
  - Estados: Panel o tarjeta para preguntar sin agregar al chat; descartar la respuesta; acción «Bifurcar desde aquí» en un mensaje; chat bifurcado con enlace al original.
- [ ] **Posponer chats** — Nuevo. Release: `1.6.2`.
  - Estados: Menú del chat con opciones de hora y hora personalizada; sección de pospuestos en la sidebar; chat que vuelve porque necesita al usuario; archivar terminados con Deshacer.
- [ ] **Ventana dividida** — Nuevo. Release: `1.6.3`.
  - Estados: Dos o más sesiones lado a lado, cada una con su composer; panel activo; agregar, redimensionar y cerrar divisiones; ventana angosta. [pendiente: ¿entra en 2.0?]
- [ ] **Vista general de sesiones** — Nuevo. Release: `1.6.4`.
  - Estados: Todas las sesiones por proyecto con estado en vivo; filtros; sesiones que necesitan al usuario; vacía; ventana angosta. `overview.elyx` es el catálogo del diseño, no esta vista.
- [ ] **Importar conversaciones** — Nuevo. Release: `1.6.5`, `1.6.6`.
  - Estados: Elegir origen (Claude Code, Codex, OpenCode, Zeron u otras apps); buscar historiales; seleccionar y asignar proyectos; duplicados; progreso; resultado y errores; chat importado de solo lectura. [pendiente: apps de origen]
- [ ] **Historial de sesiones** — Nuevo. Release: `1.6.7`.
  - Estados: Sesiones pasadas por fecha, incluidas las archivadas; búsqueda y filtros; cargar más; vacío.
- [ ] **Comentarios en el diff** — Nuevo. Release: `1.6.8`.
  - Estados: Acción al pasar sobre una línea; comentar una línea; comentarios pendientes; editar y borrar; agregar al prompt.

#### Serie 1.7 — Evolución de la memoria (Etch)

- [ ] **Panel de memoria** — Nuevo. Release: `1.7.3`, `1.7.1`.
  - Estados: Lista por proyecto con objetivo, arreglo, preferencia y decisión; filtros; editar, enlazar y olvidar con confirmación; historial de decisiones reemplazadas; enlace al turno; vacío y memoria apagada.
- [ ] **Memoria — búsqueda por significado** — Nuevo. Release: `1.7.2`.
  - Estados: Resultados por texto y por significado; preparación del modelo local; modelo no disponible y búsqueda solo por texto.
- [ ] **Memoria por workspace** — Nuevo. Release: `1.7.4`.
  - Estados: Memoria separada o compartida; indicador de alcance en cada recuerdo. Esperar la decisión pendiente.
- [ ] **Memoria de subagentes y bots** — Nuevo. Release: `1.7.5`.
  - Estados: Indicador en el chat del hijo y en el formulario del bot sobre qué memoria del proyecto reciben.
- [ ] **Exportar e importar memoria** — Nuevo. Release: `1.7.6`.
  - Estados: Elegir proyecto; vista previa de importación; duplicados; resultado y error; aviso de que no se exportan secretos.
- [ ] **Memoria — retención y diarios** — Nuevo. Release: `1.7.7`.
  - Estados: Regla de retención visible, editable y apagable; diarios de 7 días.
- [ ] **Memoria — revisión opcional** — Nuevo. Release: `1.7.8`.
  - Estados: Interruptor apagado por defecto; revisión en curso; propuestas para aceptar o descartar; sin propuestas.

#### Serie 1.8 — Más agentes, terminales y actualizaciones

- [ ] **Agregar agente ACP** — Nuevo. Release: `1.8.0`, `1.8.1`.
  - Estados: Formulario con nombre, comando, argumentos e ícono; probar conexión; conectado y sus capacidades; error; editar y quitar. Sumar los agentes que Carlos elija.
- [ ] **Agentes en la terminal** — Nuevo. Release: `1.8.2`.
  - Estados: Pestaña de terminal y fila de sidebar con el agente trabajando, terminado o esperando al usuario.
- [ ] **Actualización en caliente** — Nuevo. Release: `1.8.3`.
  - Estados: Actualizar sin detener agentes; actualizando y reconectando; terminado; fallo.
- [ ] **Ventana en Linux** — Nuevo. Release: `1.8.4`.
  - Estados: Barra de título y controles de ventana, menús, bandeja y selector de archivos; claro y oscuro. [pendiente: ¿entra en 2.0?]
- [ ] **Ventana en Windows** — Nuevo. Release: `1.8.5`.
  - Estados: Barra de título y controles de ventana, menús y bandeja del sistema; claro y oscuro. [pendiente: ¿entra en 2.0?]
- [ ] **Atajos por plataforma** — Nuevo. Release: `1.8.6`.
  - Estados: Variantes macOS, Linux y Windows de la hoja de atajos, menús y ayudas: Ctrl en lugar de ⌘ donde corresponda.
- [ ] **Matemáticas dentro del párrafo** — Ajuste. Release: `1.8.7`.
  - Estados: Fórmulas cortas y altas dentro de una línea; ajuste de línea; fórmula incompleta o inválida.
- [ ] **Orquestación — agentes nietos** — Ajuste. Release: `1.8.8`.
  - Estados: Píldora con dos niveles; navegación de regreso por la cadena; límite de profundidad. El formulario de rol personalizado ya existe en `settings-details.elyx`.

#### Serie 1.9 — Remoto, iPhone y computer use

- [ ] **Ajustes — Acceso remoto** — Nuevo. Release: `1.9.1`, `1.9.9`.
  - Estados: Túnel apagado, iniciando y activo; QR de emparejamiento; QR vencido; confirmar dispositivo; dispositivos emparejados y revocación; actividad reciente; error del túnel.
- [ ] **iPhone — emparejamiento** — Nuevo. Release: `1.9.2`.
  - Estados: Bienvenida; permiso de cámara; escaneo del QR; código inválido; conectado.
- [ ] **iPhone — sesiones y conversación** — Nuevo. Release: `1.9.2`.
  - Estados: Lista de sesiones por proyecto; leer conversación; responder; Mac desconectado o dormido; reconectando.
- [ ] **iPhone — permisos y preguntas** — Nuevo. Release: `1.9.2`.
  - Estados: Permitir una vez, rechazar y responder preguntas; comando largo; ya respondido desde el Mac; envío fallido.
- [ ] **iPhone — adjuntos** — Nuevo. Release: `1.9.2`, `1.9.0`.
  - Estados: Elegir foto o archivo; subiendo; fallo y reintento; archivo rechazado.
- [ ] **iPhone — notificaciones** — Nuevo. Release: `1.9.3`.
  - Estados: Solicitud de permiso; notificación de un chat que necesita al usuario; notificaciones desactivadas.
- [ ] **Servidores SSH** — Nuevo. Release: `1.9.4`.
  - Estados: Lista vacía y con servidores; agregar servidor; conectando; confirmar la identidad del servidor; autenticación fallida; desconectado y reconectando; elegir servidor en una sesión nueva.
- [ ] **Mover una sesión a otra máquina** — Nuevo. Release: `1.9.5`.
  - Estados: Elegir destino; resumen de rama, cambios y conversación; progreso; terminado; conflicto; fallo y reintento.
- [ ] **Disparadores externos** — Nuevo. Release: `1.9.6`.
  - Estados: Conectar GitHub, Slack, Linear, Sentry o Vercel; elegir evento, proyecto y agente; activo y pausado; túnel desconectado; eventos recibidos y rechazados.
- [ ] **Computer use — permisos y control** — Nuevo. Release: `1.9.8`.
  - Estados: Permisos de macOS concedidos y denegados; confirmar qué puede controlar el agente; indicador visible de control activo con botón para detener. Depende de la prueba de 1.9.7. [pendiente: ¿entra en 2.0?]
- [ ] **Computer use — pasos revisables** — Nuevo. Release: `1.9.8`.
  - Estados: Línea de tiempo con el detalle de cada paso; anterior y siguiente; paso fallido o detenido por el usuario.

#### Serie 1.10 — Cierre de la 2.0.0

- [ ] **Migración de datos — opcional** — Ajuste. Release: `1.10.6`.
  - Estados: Aviso de migración en curso y de migración fallida, solo si la migración no es inmediata. El plan pide migrar sin perder datos, pero no define esta pantalla.

## Diseños existentes agregados al plan y otros detalles

Las funciones que ya estaban diseñadas y no tenían una tarea explícita quedaron agregadas al plan:

- **Abrir al iniciar sesión en el Mac:** Ajustes generales incluye «Launch at login» (`design/blocks/settings-pages.elyx`). Tarea en **0.13.10**.
- **Personalizar atajos:** `settings-details.elyx` permite cambiar un atajo presionando teclas nuevas. La 0.6.7 y la 0.13.5 hablan de mostrar atajos y de su sección en Ajustes, pero no de editarlos. La edición de atajos está en **1.4.12**. Los atajos configurables de workspaces siguen en 1.1.4.
- **Actualización automática:** Ajustes generales incluye «Update by itself», que instala al salir. La 0.14.6 define un aviso de versiones nuevas; la instalación automática está en **0.14.7**.
- **Crear skills y agregar servidores MCP a mano:** `settings-details.elyx` dibuja los formularios «New skill» y «New server». La serie 1.4 cubre encontrar, buscar e instalar, La creación manual de skills está en **1.4.10** y agregar un servidor MCP a mano está en **1.4.11**.
- **Marketing:** `design/marketing/instagram-recap.elyx` queda fuera del plan de forma explícita; no es una función de la app.
- **Diferencia con `@`:** `docs/redesign.md`, `commands.elyx`, `bot-mention.elyx` y `blocks/command.elyx` todavía dicen que los bots se llaman con `/` y que `@` apunta a archivos y chats. Hay que actualizar el diseño y la documentación.

## Inventario del diseño actual

94 archivos `.elyx`: 51 en `screens/`, 29 en `blocks/`, 8 en `components/`, 5 en `tokens/` y 1 en `marketing/`. Además hay 108 archivos en `design/assets/`: marca, bots, estados, barra de menús, workspaces, proveedores, íconos y perfil.

### Pantallas — `design/screens/`

| Archivo | Qué cubre | Tableros exportados |
|---|---|---|
| `agents.elyx` | Aprobación, lista y chat de agentes hijos | `agentsStart`, `agentsOpen`, `agentChat` |
| `attachments.elyx` | Arrastrar, adjuntar, enviar y abrir archivos e imágenes | `dropFiles`, `attached`, `sentFiles`, `openImage` |
| `bot-chat.elyx` | Chat con un bot y propuesta de mensaje | `botChat` |
| `bot-chief.elyx` | Chat inicial de Chief | `chief` |
| `bot-mention.elyx` | Llamar a un bot, hoy con / | `mentionBot`, `botInChat` |
| `bot-new.elyx` | Crear un bot y elegir su modelo | `newBot`, `botModel` |
| `bots-hidden.elyx` | Bots plegados en la sidebar | `botsHidden` |
| `bots.elyx` | Lista de bots y primer uso | `bots`, `firstBot` |
| `changes.elyx` | Panel lateral de cambios | `changes` |
| `chats.elyx` | Menú, renombrar, archivar, borrar y archivados | `chatActions`, `chatRename`, `chatArchived`, `chatDelete`, `archivedChats` |
| `collapsed.elyx` | Sidebar oculta | `collapsed` |
| `commands.elyx` | Menús / y @, y referencias como chips | `slashCommands`, `atCommands`, `references` |
| `connect.elyx` | Conectar, instalar, fallo e inicio de sesión de un agente | `connectAgent`, `connectInstall`, `connectFailed`, `connectSignIn` |
| `context.elyx` | Detalle y estado lleno del anillo de contexto | `contextHover`, `contextFull` |
| `disconnected.elyx` | Daemon desconectado | `disconnected` |
| `edges.elyx` | Carga, sin proyectos y ventana mínima | `loadingChat`, `noProjects`, `narrow`, `narrowSidebar` |
| `error.elyx` | Error del proveedor | `failed` |
| `extensions.elyx` | Skills, MCP, plugins y recuperación de bots | `projectSkills`, `findSkills`, `installSkill`, `agentServers`, `findServers`, `serverSignIn`, `settingsPlugins`, `pluginDetail`, `deleteChief`, `recoverBots` |
| `first-run.elyx` | Primer inicio | `firstRun` |
| `followups.elyx` | Fallo de un agente, integración pospuesta, borrar workspace y límite de bots | `agentFailed`, `joinWaiting`, `deleteWorkspace`, `botsLimit` |
| `formatting.elyx` | Bloques de formato de las respuestas | `formatting` |
| `home.elyx` | Inicio y nueva tarea | `newTask` |
| `join.elyx` | Revisión, prueba conjunta, solapamientos e integración | `joinAsk`, `joinReview`, `joinOverlap`, `joined` |
| `keyboard.elyx` | Navegación por teclado | `keyboard` |
| `light.elyx` | Variantes del tema claro |  |
| `limits.elyx` | Límites de suscripción, sesión cerrada, contexto, red y carpeta perdida | `planLimit`, `planWaiting`, `signedOut`, `contextLimit`, `noInternet`, `folderGone` |
| `many-workspaces.elyx` | Más de cuatro workspaces | `manyWorkspaces`, `allWorkspaces`, `hiddenWorkspace` |
| `menubar.elyx` | Menú de la barra de macOS y estados de su ícono | `menuBarOpen`, `menuBarQuiet`, `menuBarStates`, `settingsMenuBar` |
| `mode-menu.elyx` | Modos del agente | `modePicker` |
| `model-menu.elyx` | Modelo, favoritos y esfuerzo | `modelPicker`, `starredModels` |
| `overview.elyx` | Catálogo general del diseño |  |
| `palette.elyx` | Paleta de comandos ⌘K | `search` |
| `panel-files.elyx` | Panel lateral de archivos | `files` |
| `panel-terminal.elyx` | Terminal inferior, sola y con panel lateral | `terminal`, `terminalWithChanges` |
| `permission.elyx` | Tarjeta de permiso | `permission` |
| `profile.elyx` | Perfil, estadísticas y edición | `profile`, `profileEdit` |
| `project-menu.elyx` | Selección del proyecto de la tarea | `projectPicker` |
| `question.elyx` | Tarjeta de pregunta | `question` |
| `queue.elyx` | Cola, edición y redirección de mensajes | `queue`, `queueEdit`, `queueDraft`, `steered` |
| `reading.elyx` | Búsqueda en el chat, marcas y razonamiento | `findInChat`, `jumpInChat`, `readThinking` |
| `rewind.elyx` | Confirmación de rewind | `rewind` |
| `session.elyx` | Sesión terminada | `session` |
| `settings-all.elyx` | Resto de las secciones de Ajustes | `settingsAppearance`, `settingsNotifications`, `settingsProviders`, `settingsBots`, `settingsSkills`, `settingsServers`, `settingsPermissions`, `settingsProjects`, `settingsAbout`, `settingsOrchestration` |
| `settings-details.elyx` | Detalles de proveedor, rol, skill, MCP, proyecto y atajos | `settingsProvider`, `settingsRole`, `settingsSkill`, `settingsServer`, `settingsProject`, `settingsKeys` |
| `settings.elyx` | Ajustes generales | `settings` |
| `solid.elyx` | Ventana sin translucidez | `solid` |
| `steps.elyx` | Turno abierto con sus pasos | `steps` |
| `system.elyx` | Ícono de la app, notificaciones y menús de macOS | `appIcons`, `notifications`, `menuBar` |
| `tasks.elyx` | Tareas del agente | `tasks`, `tasksDone` |
| `working.elyx` | Turno en curso | `working` |
| `workspaces.elyx` | Workspaces: cambiar, crear y mover | `workWorkspace`, `personalWorkspace`, `newWorkspace`, `moveProject`, `editWorkspace`, `oneWorkspace` |

### Bloques — `design/blocks/`

| Archivo | Qué cubre | Cantidad de elementos exportados |
|---|---|---|
| `agents.elyx` | Agentes hijos y orquestación | 8 |
| `attach.elyx` | Adjuntos | 6 |
| `bot.elyx` | Bots | 23 |
| `brand.elyx` | Marca | 2 |
| `card.elyx` | Tarjetas de permiso, pregunta y rewind | 3 |
| `chats.elyx` | Gestión de chats | 6 |
| `command.elyx` | Menús de comandos y referencias | 7 |
| `composer.elyx` | Composer | 7 |
| `connect.elyx` | Conexión de agentes | 4 |
| `conversation.elyx` | Conversación | 5 |
| `extensions.elyx` | Skills, MCP y plugins | 16 |
| `header.elyx` | Cabecera | 2 |
| `home.elyx` | Inicio | 3 |
| `join.elyx` | Integración del trabajo | 7 |
| `menu.elyx` | Menús de modelos y proyectos | 10 |
| `menubar.elyx` | Barra de menús | 8 |
| `palette.elyx` | Paleta de comandos | 2 |
| `profile.elyx` | Perfil | 8 |
| `reading.elyx` | Lectura y búsqueda en el chat | 10 |
| `settings-details.elyx` | Detalles de Ajustes | 11 |
| `settings-pages.elyx` | Páginas de Ajustes | 11 |
| `side-panel.elyx` | Panel lateral | 8 |
| `sidebar.elyx` | Sidebar | 1 |
| `system.elyx` | Sistema macOS | 7 |
| `terminal.elyx` | Terminal | 4 |
| `tray.elyx` | Bandejas y píldoras sobre el composer | 13 |
| `turn.elyx` | Turnos y contenido de respuestas | 15 |
| `window.elyx` | Ventana | 1 |
| `workspace.elyx` | Workspaces | 17 |

### Componentes — `design/components/`

| Archivo | Qué cubre | Cantidad de elementos exportados |
|---|---|---|
| `context.elyx` | Anillo de contexto | 7 |
| `control.elyx` | Controles | 23 |
| `effort.elyx` | Control de esfuerzo | 5 |
| `icon.elyx` | Íconos | 47 |
| `row.elyx` | Filas | 24 |
| `setting.elyx` | Controles de Ajustes | 10 |
| `states.elyx` | Estados comunes y carga | 2 |
| `text.elyx` | Tipografía y texto | 10 |

### Tokens — `design/tokens/`

| Archivo | Qué cubre | Cantidad de elementos exportados |
|---|---|---|
| `color-light.elyx` | Colores del tema claro | 1 |
| `color.elyx` | Colores del tema oscuro | 1 |
| `radius.elyx` | Radios | 1 |
| `space.elyx` | Espaciado | 1 |
| `type.elyx` | Tipografía | 2 |

### Marketing — `design/marketing/`

| Archivo | Qué cubre | Cantidad de elementos exportados |
|---|---|---|
| `instagram-recap.elyx` | Carrusel de resumen para Instagram | 8 |

El tema claro tiene sus propios tokens (`color-light.elyx`) y una pantalla de muestra (`light.elyx`); la mayoría de las pantallas están dibujadas en oscuro. La ventana angosta aparece principalmente en `edges.elyx`.

## Detalle por release

| Release | Contenido | Cobertura |
|---|---|---|
| `0.4.0` | Tag `v0.4.0` del estado actual | Sin interfaz propia |
| `0.5.0` | Preparar el plan y la línea base | Sin interfaz propia |
| `0.5.1` | Tokens del rediseño | Diseñado |
| `0.5.2` | Ventana y material | Diseñado |
| `0.5.3` | Controles y estados comunes | Diseñado |
| `0.5.4` | Sidebar rediseñada | Diseñado |
| `0.5.5` | Cabecera de la conversación | Diseñado |
| `0.5.6` | Turno rediseñado: la respuesta primero | Diseñado |
| `0.5.7` | Filas de herramientas y razonamiento | Diseñado |
| `0.5.8` | Formato de las respuestas | Parcial |
| `0.5.9` | Revisión de la serie | Sin interfaz propia |
| `0.6.0` | Composer flotante | Diseñado |
| `0.6.1` | Menú de modelo y esfuerzo | Diseñado |
| `0.6.2` | Anillo de contexto | Diseñado |
| `0.6.3` | Cola como píldora | Diseñado |
| `0.6.4` | Tarjetas de permisos, preguntas y rewind | Diseñado |
| `0.6.5` | Desconexión, errores y cola de avisos | Diseñado |
| `0.6.6` | Ventanas angostas, carga y vacíos | Diseñado |
| `0.6.7` | Teclado y atajos al estilo macOS | Diseñado |
| `0.6.8` | Ícono de la app y marca | Diseñado |
| `0.6.9` | Cierre del rediseño de lo existente | Sin interfaz propia |
| `0.7.0` | Registro de proveedores en el core | Sin interfaz propia |
| `0.7.1` | Protocolo y cliente | Sin interfaz propia |
| `0.7.2` | Daemon con todos los proveedores | Sin interfaz propia |
| `0.7.3` | Menú de modelos por proveedor | Parcial |
| `0.7.4` | Contrato de Claude Code | Sin interfaz propia |
| `0.7.5` | Adaptador de Claude Code: turno básico | Sin interfaz propia |
| `0.7.6` | Claude Code: permisos, preguntas y adjuntos | Sin interfaz propia |
| `0.7.7` | Claude Code: modelo, esfuerzo y modos | Sin interfaz propia |
| `0.7.8` | Claude Code: continuidad y rewind | Sin interfaz propia |
| `0.7.9` | Prueba con tres proveedores | Sin interfaz propia |
| `0.8.0` | Crate ACP compartido | Sin interfaz propia |
| `0.8.1` | Antigravity: turno básico | Sin interfaz propia |
| `0.8.2` | Antigravity: resto del Driver | Sin interfaz propia |
| `0.8.3` | Muse Code: turno básico | Sin interfaz propia |
| `0.8.4` | Muse Code: resto del Driver | Sin interfaz propia |
| `0.8.5` | Detección de agentes | Sin interfaz propia |
| `0.8.6` | Conectar un agente | Parcial |
| `0.8.7` | Primer inicio y nueva tarea | Diseñado |
| `0.8.8` | Estructura de Ajustes | Parcial |
| `0.8.9` | Pruebas reales con cinco agentes | Sin interfaz propia |
| `0.9.0` | Editor del composer | Diseñado |
| `0.9.1` | Gestión de chats | Diseñado |
| `0.9.2` | Archivar y borrar chats | Diseñado |
| `0.9.3` | Adjuntos por bytes | Sin interfaz propia |
| `0.9.4` | Arrastrar, pegar y ver adjuntos | Parcial |
| `0.9.5` | Cola editable | Diseñado |
| `0.9.6` | Redirigir sin cancelar | Parcial |
| `0.9.7` | Búsqueda | Parcial |
| `0.9.8` | Tareas del agente y duraciones | Diseñado |
| `0.9.9` | Menús `/` y `@` | Parcial |
| `0.10.0` | Diffs en Git | Sin interfaz propia |
| `0.10.1` | Tarjeta de archivos cambiados y panel de cambios | Diseñado |
| `0.10.2` | Panel de archivos | Diseñado |
| `0.10.3` | Worktrees en Git y core | Sin interfaz propia |
| `0.10.4` | Sesión en un worktree | Falta |
| `0.10.5` | Avisos de conflicto | Falta |
| `0.10.6` | Preparar worktrees por proyecto | Diseñado |
| `0.10.7` | Limpieza de worktrees | Falta |
| `0.10.8` | Terminal en el daemon | Sin interfaz propia |
| `0.10.9` | Panel de terminal | Parcial |
| `0.11.0` | Servidores MCP por sesión en el Driver | Sin interfaz propia |
| `0.11.1` | MCP en Codex y Claude Code | Sin interfaz propia |
| `0.11.2` | Servidor MCP local | Sin interfaz propia |
| `0.11.3` | Sesiones hijas | Diseñado |
| `0.11.4` | Rol Explore | Diseñado |
| `0.11.5` | Aprobación y límites | Parcial |
| `0.11.6` | Píldora de agentes | Diseñado |
| `0.11.7` | Preguntas de los hijos | Parcial |
| `0.11.8` | Detener y fallos | Parcial |
| `0.11.9` | Roles en Ajustes y prueba real | Diseñado |
| `0.12.0` | Rol Build | Diseñado |
| `0.12.1` | Rol Review y devoluciones | Diseñado |
| `0.12.2` | Prueba conjunta | Parcial |
| `0.12.3` | Datos del core | Sin interfaz propia |
| `0.12.4` | Tarjeta de propuesta | Diseñado |
| `0.12.5` | Integrar y deshacer | Diseñado |
| `0.12.6` | Carpeta cambiada y «Ahora no» | Parcial |
| `0.12.7` | Plan compartido | Falta |
| `0.12.8` | Límites y errores | Diseñado |
| `0.12.9` | Esperas y contexto lleno | Diseñado |
| `0.13.0` | Daemon activo con la ventana cerrada | Parcial |
| `0.13.1` | Turnos interrumpidos | Falta |
| `0.13.2` | Notificaciones y Dock | Parcial |
| `0.13.3` | Ícono de la barra de menús | Diseñado |
| `0.13.4` | Lista de la barra de menús | Diseñado |
| `0.13.5` | Ajustes restantes de la 1.0 | Diseñado |
| `0.13.6` | Memoria interna al estilo de Etch | Sin interfaz propia |
| `0.13.7` | Captura desde el daemon | Sin interfaz propia |
| `0.13.8` | Índice al iniciar y herramientas de memoria | Falta |
| `0.13.9` | Cuidado de la memoria y extensiones locales | Parcial |
| `0.13.10` | Abrir al iniciar sesión | Diseñado |
| `0.14.0` | Rendimiento | Sin interfaz propia |
| `0.14.1` | Limpieza de datos | Sin interfaz propia |
| `0.14.2` | Revisión visual completa | Sin interfaz propia |
| `0.14.3` | Pruebas reales | Sin interfaz propia |
| `0.14.4` | Seguridad | Sin interfaz propia |
| `0.14.5` | Paquete universal de macOS | Sin interfaz propia |
| `0.14.6` | Aviso de versiones nuevas | Parcial |
| `0.14.7` | Actualización automática | Parcial |
| `0.14.8` | Lista E2E ampliada | Sin interfaz propia |
| `0.14.9` | Uso real | Sin interfaz propia |
| `0.14.10` | Documentación final | Sin interfaz propia |
| `1.0.0` | Publicar | Sin interfaz propia |
| `1.1.0` | Datos de workspaces | Sin interfaz propia |
| `1.1.1` | Carpetas en la sidebar | Diseñado |
| `1.1.2` | Crear, editar y borrar | Diseñado |
| `1.1.3` | Mover proyectos | Diseñado |
| `1.1.4` | Cambiar de workspace | Diseñado |
| `1.1.5` | Más de cuatro | Diseñado |
| `1.1.6` | Alcance de la búsqueda y avisos | Parcial |
| `1.1.7` | Barra de menús por workspace | Diseñado |
| `1.1.8` | Plan compartido y memoria por workspace | Falta |
| `1.1.9` | Revisión de workspaces | Sin interfaz propia |
| `1.2.0` | Vista de solo lectura | Sin interfaz propia |
| `1.2.1` | Entidad bot | Sin interfaz propia |
| `1.2.2` | Chief | Diseñado |
| `1.2.3` | Bots en la sidebar | Diseñado |
| `1.2.4` | Chat con un bot | Diseñado |
| `1.2.5` | Crear y editar bots | Diseñado |
| `1.2.6` | Bots por `@` | Parcial |
| `1.2.7` | Disparadores y límites | Diseñado |
| `1.2.8` | Borrar y recuperar | Diseñado |
| `1.2.9` | Ajustes de bots | Diseñado |
| `1.3.0` | Bots limitados a un workspace | Diseñado |
| `1.3.1` | Qué bots leen un chat | Diseñado |
| `1.3.2` | Texto no confiable | Sin interfaz propia |
| `1.3.3` | Programador en el core | Sin interfaz propia |
| `1.3.4` | Bots programados | Diseñado |
| `1.3.5` | Tareas programadas | Falta |
| `1.3.6` | Horarios en lenguaje natural | Falta |
| `1.3.7` | Despertar el Mac | Falta |
| `1.3.8` | Historial de ejecuciones | Falta |
| `1.3.9` | Revisión | Sin interfaz propia |
| `1.4.0` | Skills encontradas | Diseñado |
| `1.4.1` | Skills por proyecto y por agente | Diseñado |
| `1.4.2` | Compartir skills | Diseñado |
| `1.4.3` | Buscar e instalar skills | Parcial |
| `1.4.4` | Servidores MCP existentes | Diseñado |
| `1.4.5` | MCP de Círculo para todos | Diseñado |
| `1.4.6` | OAuth de MCP | Parcial |
| `1.4.7` | Buscar servidores MCP | Diseñado |
| `1.4.8` | Plugins | Diseñado |
| `1.4.9` | `/` completo | Parcial |
| `1.4.10` | Crear skills a mano | Diseñado |
| `1.4.11` | Agregar servidores MCP a mano | Diseñado |
| `1.4.12` | Personalizar atajos | Diseñado |
| `1.5.0` | Totales por día | Sin interfaz propia |
| `1.5.1` | Pie de la sidebar | Diseñado |
| `1.5.2` | Pantalla de perfil | Parcial |
| `1.5.3` | El año en cuadros | Parcial |
| `1.5.4` | Totales, proyectos y modelos | Parcial |
| `1.5.5` | Editor de perfil | Parcial |
| `1.5.6` | Copiar como imagen | Parcial |
| `1.5.7` | Nombre para agentes y bots | Diseñado |
| `1.5.8` | Uso del plan | Diseñado |
| `1.5.9` | Revisión del perfil | Sin interfaz propia |
| `1.6.0` | Segunda opinión | Falta |
| `1.6.1` | Preguntas al margen | Falta |
| `1.6.2` | Posponer y archivar terminados | Falta |
| `1.6.3` | Dividir la ventana | Falta |
| `1.6.4` | Vista general de sesiones | Falta |
| `1.6.5` | Importar conversaciones de los CLIs | Falta |
| `1.6.6` | Importar desde Zeron u otras apps | Falta |
| `1.6.7` | Historial de sesiones | Falta |
| `1.6.8` | Comentarios en líneas del diff | Falta |
| `1.6.9` | Revisión | Sin interfaz propia |
| `1.7.0` | Reglas de destilado más finas | Sin interfaz propia |
| `1.7.1` | Decisiones enlazadas | Falta |
| `1.7.2` | Búsqueda por significado | Falta |
| `1.7.3` | Panel de memoria | Falta |
| `1.7.4` | Memoria por workspace | Falta |
| `1.7.5` | Memoria de subagentes y bots | Falta |
| `1.7.6` | Exportar e importar memoria | Falta |
| `1.7.7` | Retención y diarios | Falta |
| `1.7.8` | Revisión opcional de sesiones | Falta |
| `1.7.9` | Medición y revisión | Sin interfaz propia |
| `1.8.0` | Perfil ACP genérico | Falta |
| `1.8.1` | Más agentes | Falta |
| `1.8.2` | Agentes en la terminal | Falta |
| `1.8.3` | Actualizaciones en caliente | Falta |
| `1.8.4` | Linux | Falta |
| `1.8.5` | Windows | Falta |
| `1.8.6` | Atajos por plataforma | Falta |
| `1.8.7` | Matemáticas en línea | Parcial |
| `1.8.8` | Roles personalizados y nietos | Parcial |
| `1.8.9` | Revisión | Sin interfaz propia |
| `1.9.0` | Contrato de adjuntos remotos | Sin interfaz propia |
| `1.9.1` | Túnel y emparejamiento | Falta |
| `1.9.2` | App de iPhone | Falta |
| `1.9.3` | Avisos en el iPhone | Falta |
| `1.9.4` | Servidores por SSH | Falta |
| `1.9.5` | Mover una sesión | Falta |
| `1.9.6` | Disparadores externos | Falta |
| `1.9.7` | Computer use: prueba | Sin interfaz propia |
| `1.9.8` | Computer use: pasos revisables | Falta |
| `1.9.9` | Seguridad del remoto | Falta |
| `1.10.0` | Rendimiento | Sin interfaz propia |
| `1.10.1` | Revisión visual | Sin interfaz propia |
| `1.10.2` | Accesibilidad | Sin interfaz propia |
| `1.10.3` | Seguridad y privacidad | Sin interfaz propia |
| `1.10.4` | Pruebas reales | Sin interfaz propia |
| `1.10.5` | Paquetes | Sin interfaz propia |
| `1.10.6` | Migraciones | Sin interfaz propia |
| `1.10.7` | Uso real | Sin interfaz propia |
| `1.10.8` | Documentación | Sin interfaz propia |
| `1.10.9` | Notas de versión | Sin interfaz propia |
| `2.0.0` | Publicar | Sin interfaz propia |
