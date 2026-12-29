# Círculo — Plan de implementación (hasta 2.0.0)

- **Estado:** Plan aprobado por Carlos (28 dic 2026). Reemplaza el plan anterior.
- **Relacionado:** [PRD](prd.md) · [TRD](trd.md) · [Rediseño](redesign.md) · `design/screens/overview.elyx`
- **Meta:** llevar Círculo hasta **2.0.0**. Primero se aplica el rediseño aprobado en Elyx a todo lo que ya existe; después se completa la 1.0.0 con las funciones nuevas y las ideas de Diri que sirven; de la 1.1 a la 2.0.0 entra lo que el rediseño dibujó y quedó para después.
- **Base revisada:** `main` en `bf263e4` (27 dic 2026).

## Cómo leer este plan

- **Versiones.** En general, cada serie va de `0.x.0` a `0.x.9` y cierra con algo usable. Las series `0.13`, `0.14` y `1.4` tienen releases adicionales para las funciones que ya estaban diseñadas y no tenían tarea. Los tags `v0.1.0` a `v0.3.1` son de la app anterior en Go; `AGENTS.md` dice que la línea Rust sigue en `v0.4.0`.
- **`v0.4.0` es el estado actual.** Carlos decidió etiquetar como `v0.4.0` el estado actual de `main` (`bf263e4` o uno posterior) antes de empezar el rediseño. Por eso el rediseño empieza en la serie `0.5` y todo lo que seguía se corrió un número. Etiquetar es una acción sobre el repositorio y se hace solo con la aprobación de Carlos.
- **Series `0.14` y `1.10`.** La convención de Carlos numera las series de una versión mayor con un dígito, pero la 1.0 necesita la serie `0.14` y la 2.0 necesita la `1.10`. Se mantienen como series de cierre en vez de juntar trabajo distinto en una sola serie.
- **Tareas.** Cada línea es una tarea acotada para un agente de código enfocado, con su criterio de aceptación (**Listo cuando**). Una tarea, una rama y commits granulares, como pide `AGENTS.md`.
- **Diseño.** Cada tarea de interfaz nombra los archivos de `design/` que implementa. La comparación se hace con capturas de la app al mismo tamaño que el diseño.
- **Marcas.** `[pendiente]` es una decisión de Carlos. `[verificar]` es un punto técnico que hay que comprobar en la documentación oficial o con una prueba antes de construirlo.
- **Trabajo en paralelo.** El orquestador puede lanzar en paralelo todos los subagentes que hagan falta cuando las tareas no dependan entre sí, usando solo los modelos de las suscripciones de Carlos (Muse Ember 1.1 y DeepSeek V4.1 Flash 1214 de OpenCode). Va por partes y pregunta antes de decidir algo abierto. Dos tareas que tocan el mismo crate no corren a la vez sin coordinarse.
- **Referencias: ideas sí, código nunca.** Waku es GPL-3.0 y **Diri es AGPL-3.0**; Círculo es **MIT**. De Diri se toman solo ideas y comportamiento público, descritos en especificaciones propias; la implementación se escribe en Rust desde esas especificaciones, sin copiar ni traducir código, assets, textos ni pruebas de Diri ni del fork de Diri. Incorporar código AGPL obligaría a distribuir Círculo bajo AGPL.

## Historial: lo que ya está hecho

Se conserva como registro. El detalle de cada punto sigue en el historial de Git y en `memory.md`.

### Fase 0 — Cimientos
- [x] Documentos, `AGENTS.md`, workspace de Cargo con GPUI, límites entre crates y CI en macOS.

### Fase 1 — Core y primer proveedor
- [x] Protocolo neutral versionado, trait `Driver` y proveedor demo.
- [x] Core, daemon en loopback con token, crate cliente y app que supervisa el daemon.
- [x] Adaptador de OpenCode por ACP.
- [x] Persistencia SQLite (`~/.circulo/circulo.db`), ajustes y almacén de adjuntos por contenido.
- [x] Continuidad de sesión: un proceso de agente por sesión, `session/load` al reiniciar y cierre sin procesos huérfanos.

### Fase 2 — Superficie de control compartida
- [x] Descubrimiento y cambio de modelo y esfuerzo de razonamiento.
- [x] Cola de mensajes y redirección (`Steer` hoy pone el texto primero y cancela el turno en curso).
- [x] Detener el turno (`CancelTurn`).

### Fase 3 — Segundo proveedor y Git
- [x] Proyectos desde el chip del composer.
- [x] Checkpoints de Git al inicio y al final de cada turno (`refs/circulo/...`) y rama real en el pie.
- [x] Rewind que tiene en cuenta la conversación: archivos, transcripción y contexto del agente.
- [x] Adaptador de Codex por `codex app-server`.
- [x] Uso: proporción de contexto o tokens, y costo.

### Fase 4 — Pulido de la interfaz
- [x] Sidebar desde la base de datos, agrupada por fecha.
- [x] Markdown (enlaces que abren en el navegador) y matemáticas en bloque; las matemáticas en línea siguen como chip.
- [x] Adjuntos de imágenes y archivos de texto como chips.
- [x] Tarjetas de permisos y de preguntas.
- [x] Composer, filas de herramientas y botón para volver al final.
- [x] Aviso de conexión perdida y atajos básicos (`⌘N`, `⌘B`, `⌘↑/↓`).

### Fase 5 — Endurecimiento (parcial)
- [x] Reconexión manual: reinicia el daemon y reabre la sesión desde SQLite.

## Punto de partida

- **El rediseño no está en el plan anterior.** Se aprobó el 25 dic y se amplió el 27 dic; `docs/redesign.md` dice que todavía no se ha construido y que `docs/ui.md` describe la app como corre hoy.
- **Falta de la fase 5 anterior:** rendimiento en chats largos, pruebas con CLIs reales, empaquetado y lista E2E. La fase 6 anterior (paridad, documentación y tag v1.0) queda absorbida por la serie 0.14.
- **Bloqueo de fondo:** el core guarda un solo `driver`, elegido al arrancar el daemon con `CIRCULO_PROVIDER`. Cada sesión necesita su propio proveedor antes de tener varios agentes y orquestación.
- **Falta Claude Code**, que el README y el PRD prometen para la 1.0, y no tenía ninguna tarea. Tampoco están Antigravity ni Muse Code.
- **No existen todavía:** worktrees por sesión, diffs, panel lateral, terminal, servidor MCP, ajustes, paleta de comandos, gestión de chats, empaquetado y remoto.
- **Deudas menores:** el composer no tiene pegar, deshacer/rehacer, selección ni IME; la etiqueta de acceso es un valor fijo; la cola vive en memoria; el daemon se cierra con la app.
- **Documentos desactualizados:** `memory.md` (8 dic) y `docs/permissions.md` (dice que se cancelan todos los permisos). Se corrigen en 0.5.0.

## Decisiones de alcance

- **Primero el diseño de lo que ya existe** (series 0.5 y 0.6), sin funciones nuevas. Si una pieza del diseño necesita datos que todavía no existen (archivos cambiados, estado de sesiones no abiertas), se deja el espacio y se completa en la serie que trae esos datos.
- **1.0.0** incluye lo que prometen el README y el PRD más lo que Carlos necesita para dejar Zeron: varios proveedores por sesión, Claude Code, Antigravity, Muse Code, orquestación por MCP, worktrees, diffs, terminal, búsqueda, barra de menús y memoria interna al estilo de Etch. [pendiente: ¿la 1.0.0 tiene que reemplazar a Zeron por completo, o basta con publicar antes una 1.0 más pequeña?]
- **De 1.1 a 2.0.0** entra todo lo demás del rediseño y las ideas de Diri que quedaron fuera.
- **Decisiones de Carlos (28 dic 2026):**
  - Etiquetar el estado actual como `v0.4.0` y ajustar toda la numeración.
  - Tras una caída, pedir confirmación antes de reanudar un turno; nunca reanudar solo.
  - Memoria con **Etch**, implementada por dentro de Círculo. Engram se evaluó y se descartó.
  - macOS para **Apple silicon e Intel**, con una app universal en la 1.0. Linux y Windows siguen después de la 1.0.
  - La segunda opinión y los bots se etiquetan con `@`, como se etiqueta a una persona.
- **Fuera del plan:** el carrusel de resumen para Instagram (`design/marketing/instagram-recap.elyx`) es material de marketing, no una función de la app.

---

# Hasta 1.0.0

## Serie 0.4 — Etiquetar el estado actual

- **0.4.0 — Tag `v0.4.0` del estado actual**
  - Con la aprobación de Carlos, etiquetar como `v0.4.0` el `main` actual (`bf263e4` o uno posterior), antes de cualquier cambio del rediseño.
  - Poner `0.4.0` en `Cargo.toml` (hoy dice `0.1.0`) para que coincida con el tag.
  - Anotar en `memory.md` que `v0.4.0` es la línea base de la app en Rust antes del rediseño.
  - **Listo cuando:** el tag `v0.4.0` apunta al estado previo al rediseño, `Cargo.toml` dice `0.4.0` y la suite está en verde.

---


## Serie 0.5 — Rediseño: base visual, ventana, sidebar y conversación

Aplica el rediseño a la estructura y a la conversación que ya existen. No agrega funciones.

- **0.5.0 — Preparar el plan y la línea base**
  - Este plan ya reemplazó a `docs/implement.md` con la aprobación de Carlos.
  - Actualizar `memory.md`, `docs/permissions.md` y el README para que reflejen el estado real y el rediseño.
  - Agregar Diri (AGPL-3.0) a la regla de referencias de `AGENTS.md`.
  - Comprobar que `Cargo.toml` quedó en `0.4.0` desde 0.4.0.
  - Tomar capturas de la app actual en oscuro y claro, y medir arranque, apertura de chat, escritura y scroll en el Mac de Carlos.
  - **Listo cuando:** los documentos coinciden con el código, y las capturas y medidas quedan guardadas como referencia.
- **0.5.1 — Tokens del rediseño**
  - Pasar colores, espaciado, radios y tipografía de `design/tokens/` a `crates/ui/src/theme.rs`, con valores oscuros y claros.
  - Colores de estado: ámbar trabajando, coral te necesita, violeta en cola, verde terminado, rojo falló; los diffs usan verde y rojo.
  - **Diseño:** `design/tokens/color.elyx`, `color-light.elyx`, `space.elyx`, `radius.elyx`, `type.elyx`; `design/screens/light.elyx`.
  - **Listo cuando:** la app usa solo los tokens nuevos y el contraste de texto es de al menos 4.5:1 en las superficies sólidas de ambos temas.
- **0.5.2 — Ventana y material**
  - Ventana por defecto de 1280 × 800, sidebar de 264 y columna de lectura de 720.
  - Sidebar con el material de la ventana; conversación y paneles opacos con margen de 8.
  - Probar primero la translucidez: `docs/ui.md` registra que `WindowBackgroundAppearance::Blurred` no tiñe nada en macOS 27. [verificar]
  - **Diseño:** `design/blocks/window.elyx`, `design/screens/solid.elyx`, `collapsed.elyx`.
  - **Listo cuando:** la ventana respeta esas medidas, y si la translucidez no funciona se usa la variante sólida sin perder legibilidad.
- **0.5.3 — Controles y estados comunes**
  - Botones, botones de ícono, selectores, chips de estado y anillos de estado con reposo, hover, presión, foco de teclado y desactivado.
  - Anillo de foco neutro de 2, por fuera, sin cambiar tamaños. Lo desactivado se ve tenue, nunca oculto, y dice por qué al pasar el cursor.
  - Carga con formas grises después de un tercio de segundo, sin brillo si hay movimiento reducido. Los vacíos dicen qué hacer.
  - **Diseño:** `design/components/control.elyx`, `states.elyx`, `row.elyx`, `text.elyx`, `icon.elyx`; `design/assets/states/`.
  - **Listo cuando:** cada control tiene sus cinco estados en ambos temas y respeta el movimiento reducido del sistema.
- **0.5.4 — Sidebar rediseñada**
  - Sesiones agrupadas por proyecto en vez de por fecha, una línea por sesión, con el anillo de estado.
  - Filas de navegación `New Task` y `Search` (la búsqueda sigue sin función hasta 0.9.7), secciones plegables y el pie con Ajustes.
  - `⌘B` oculta la sidebar y la conversación conserva su ancho de lectura.
  - **Diseño:** `design/blocks/sidebar.elyx`, `design/components/row.elyx`; `design/screens/session.elyx`, `working.elyx`, `collapsed.elyx`.
  - **Listo cuando:** la sidebar coincide con el diseño en ambos temas, la navegación con `⌘↑/↓` y `Return` sigue funcionando y una lista larga se desplaza completa.
- **0.5.5 — Cabecera de la conversación**
  - Proyecto y rama pasan del pie del composer a la cabecera; título de la sesión y botones de paneles.
  - **Diseño:** `design/blocks/header.elyx`; `design/screens/session.elyx`.
  - **Listo cuando:** la cabecera muestra proyecto y rama reales y el pie del composer ya no los repite.
- **0.5.6 — Turno rediseñado: la respuesta primero**
  - El razonamiento y las herramientas de un turno se pliegan en una línea de actividad y se abren en una línea de tiempo.
  - Estados del turno: trabajando, esperando, detenido y falló, cada uno con su anillo.
  - Informar por el protocolo el estado de todas las sesiones, no solo la abierta, para que la sidebar muestre el anillo de cada una.
  - Acciones Copiar y Rewind bajo el turno terminado. La tarjeta de archivos cambiados llega en 0.10.1.
  - **Diseño:** `design/blocks/turn.elyx`, `conversation.elyx`; `design/screens/session.elyx`, `steps.elyx`, `working.elyx`.
  - **Listo cuando:** un turno terminado muestra la línea plegada y la respuesta; al abrirla aparece la línea de tiempo con los mismos datos que antes.
- **0.5.7 — Filas de herramientas y razonamiento**
  - Pasos con su estado, salida de comandos, listas y bloques de código dentro de la línea de tiempo.
  - El razonamiento se abre en el lugar, en texto más tenue; mientras se escribe queda plegado y muestra su última línea.
  - Se mantienen las reglas de render: `List` virtualizada, filas de ancho completo sin encogerse y `min_h` en filas con texto del proveedor.
  - **Diseño:** `design/components/row.elyx`, `design/blocks/turn.elyx`, `reading.elyx`; `design/screens/steps.elyx`.
  - **Listo cuando:** las filas se ven como el diseño y un chat largo sigue desplazándose sin saltos ni filas superpuestas.
- **0.5.8 — Formato de las respuestas**
  - Todos los bloques de Markdown con el estilo nuevo; enlaces subrayados y sin color, porque el color es para el estado.
  - Matemáticas en bloque y el chip de matemáticas en línea con el estilo nuevo.
  - **Diseño:** `design/screens/formatting.elyx`; `design/components/text.elyx`.
  - **Listo cuando:** cada bloque de `formatting.elyx` se ve igual en la app, en ambos temas.
- **0.5.9 — Revisión de la serie**
  - Capturas de sidebar, cabecera y conversación en oscuro y claro, comparadas con el diseño.
  - `cargo fmt`, `clippy` y `test` en verde.
  - **Listo cuando:** no quedan diferencias sin explicar y la lista está anotada en `docs/ui.md`.

## Serie 0.6 — Rediseño: composer, tarjetas, estados de ventana y sistema

Termina de aplicar el rediseño a todo lo que ya existe.

- **0.6.0 — Composer flotante**
  - Un solo composer flotante, con sus variantes: borrador, turno en curso, inicio y seguimiento.
  - Chips de adjuntos existentes con el estilo nuevo.
  - **Diseño:** `design/blocks/composer.elyx`, `attach.elyx`; `design/screens/session.elyx`, `working.elyx`, `home.elyx`.
  - **Listo cuando:** el composer coincide con el diseño en cada variante y enviar, detener y adjuntar siguen funcionando.
- **0.6.1 — Menú de modelo y esfuerzo**
  - Modelo y esfuerzo en un solo menú, con búsqueda y modelos favoritos primero. Las pestañas por proveedor llegan en 0.7.3, cuando haya varios proveedores.
  - El slider de esfuerzo reemplaza al editor flotante: se ajusta a los niveles que ofrece el agente, con puntos en el control y el anillo en Máximo; con movimiento reducido salta con un fundido corto.
  - Se quita la etiqueta fija `Full access`; el modo solo aparece si el agente informa uno.
  - **Diseño:** `design/blocks/menu.elyx`, `design/components/effort.elyx`; `design/screens/model-menu.elyx`, `mode-menu.elyx`.
  - **Listo cuando:** cambiar modelo y esfuerzo funciona igual que antes desde el menú nuevo, y no aparece ninguna etiqueta de acceso inventada.
- **0.6.2 — Anillo de contexto**
  - Anillo en el composer que se llena con el contexto usado; al pasar el cursor o enfocarlo muestra usado, entrada, salida, caché y costo.
  - Neutro hasta 80 %, luego coral. Oculto si el proveedor no informa el tamaño del contexto.
  - **Diseño:** `design/components/context.elyx`; `design/screens/context.elyx`.
  - Guardar el uso de cada turno en SQLite (sesión, proyecto, proveedor, modelo, entrada, salida, caché y hora). Hoy no se guarda, y lo que no se guarde se pierde para el perfil de la 1.5.
  - **Listo cuando:** el anillo muestra los mismos datos que mostraba el pie y se oculta cuando no hay datos, y cada turno terminado deja su uso guardado.
- **0.6.3 — Cola como píldora**
  - La cola existente pasa a una píldora sobre el composer, con la lista en orden y quitar un elemento. Editar y reordenar llegan en 0.9.5.
  - Mientras corre un turno, el borrador muestra En cola (`Return`) y Redirigir (`⌘Return`).
  - **Diseño:** `design/blocks/tray.elyx`; `design/screens/queue.elyx`.
  - **Listo cuando:** la cola se ve y se usa como en el diseño, sin cambiar su comportamiento actual.
- **0.6.4 — Tarjetas de permisos, preguntas y rewind**
  - Permiso con el comando completo, coral solo en lo que te necesita; `Return` permite una vez y `Escape` rechaza.
  - Preguntas con teclas numéricas y `Return`.
  - Rewind con `Cancel` como botón relleno, porque las otras opciones no se pueden deshacer.
  - **Diseño:** `design/blocks/card.elyx`; `design/screens/permission.elyx`, `question.elyx`, `rewind.elyx`.
  - **Listo cuando:** las tres tarjetas coinciden con el diseño y conservan su comportamiento y sus textos de advertencia.
- **0.6.5 — Desconexión, errores y cola de avisos**
  - El aviso de daemon detenido pasa a una bandeja detrás del composer, con Reconectar y Salir; el borrador se conserva.
  - El error del proveedor muestra su propio mensaje. Reintentar llega en 0.12.8.
  - **Diseño:** `design/blocks/tray.elyx`, `composer.elyx`; `design/screens/disconnected.elyx`, `error.elyx`.
  - **Listo cuando:** al detener el daemon la ventana queda en solo lectura con la bandeja nueva, y reconectar restaura la sesión.
- **0.6.6 — Ventanas angostas, carga y vacíos**
  - Mínimo 760 × 640. Bajo 960 la sidebar se oculta y se abre sobre la conversación.
  - Carga de un chat largo con formas grises solo si tarda más de un tercio de segundo; nombres largos con puntos suspensivos y el nombre completo al pasar el cursor.
  - **Diseño:** `design/screens/edges.elyx`, `collapsed.elyx`; `design/components/states.elyx`.
  - **Listo cuando:** la ventana se puede achicar hasta el mínimo sin romper el diseño y el composer funciona mientras carga.
- **0.6.7 — Teclado y atajos al estilo macOS**
  - Anillo de foco visible en la navegación por teclado; atajos escritos como `⇧⌘D` en menús y ayudas.
  - **Diseño:** `design/screens/keyboard.elyx`; `design/screens/system.elyx`.
  - **Listo cuando:** todos los atajos existentes se pueden usar solo con teclado y se muestran con la notación de macOS.
- **0.6.8 — Ícono de la app y marca**
  - Ícono con el anillo de luz recortado arriba; dentro de la app se usa la marca simplificada de un color.
  - **Diseño:** `design/blocks/brand.elyx`, `system.elyx`; `design/assets/brand/symbol.svg`, `icon-art.svg`; `design/screens/system.elyx`.
  - **Listo cuando:** el ícono se ve nítido en 16, 32, 64 y tamaño completo, y coincide con el archivo de Icon Composer de Carlos.
- **0.6.9 — Cierre del rediseño de lo existente**
  - Revisión de todas las superficies existentes contra `design/screens/overview.elyx`, en ambos temas, con ventana angosta y movimiento reducido.
  - Actualizar `docs/ui.md` para que describa la app rediseñada.
  - Compilar para `x86_64-apple-darwin` y abrir la app rediseñada en el MacBook Intel con chip T1 de Carlos, para detectar pronto problemas de GPUI o Metal en Intel. [verificar]
  - **Listo cuando:** cada superficie que existía antes del rediseño coincide con su diseño o tiene la diferencia anotada, la suite está en verde y la app abre en Intel.

## Serie 0.7 — Varios proveedores por sesión y Claude Code

- **0.7.0 — Registro de proveedores en el core**
  - Reemplazar el `driver` único por un registro de drivers y guardar el proveedor de cada sesión.
  - **Listo cuando:** dos sesiones usan proveedores distintos a la vez y las sesiones guardadas conservan el suyo al reabrir.
- **0.7.1 — Protocolo y cliente**
  - Elegir proveedor al crear una sesión y listar los proveedores disponibles.
  - **Listo cuando:** el cambio viaja en ambos lados en el mismo commit, con pruebas de compatibilidad hacia adelante.
- **0.7.2 — Daemon con todos los proveedores**
  - Registrar demo, OpenCode y Codex juntos; `CIRCULO_PROVIDER` queda solo como ayuda de desarrollo.
  - **Listo cuando:** el daemon arranca aunque falte alguno de los CLIs y lo informa.
- **0.7.3 — Menú de modelos por proveedor**
  - Una pestaña por proveedor, favoritos en la primera y búsqueda sobre todos; elegir agente al crear un chat.
  - **Diseño:** `design/blocks/menu.elyx`; `design/screens/model-menu.elyx`.
  - **Listo cuando:** se puede abrir un chat con OpenCode y otro con Codex en la misma ventana.
- **0.7.4 — Contrato de Claude Code**
  - Leer la documentación oficial y decidir la interfaz del adaptador. [pendiente: interfaz nativa de Claude Code o ACP] [verificar]
  - Revisar los términos de Anthropic sobre apps de terceros, como pide `docs/redesign.md`.
  - **Listo cuando:** existe `docs/providers/claude.md` con el contrato y la decisión.
- **0.7.5 — Adaptador de Claude Code: turno básico**
  - Crear `providers/claude`: iniciar turno, streaming de texto, razonamiento y herramientas, y cancelar.
  - **Listo cuando:** pruebas con un agente simulado cubren el ciclo de un turno.
- **0.7.6 — Claude Code: permisos, preguntas y adjuntos**
  - **Listo cuando:** las tarjetas de permisos y preguntas funcionan con Claude Code y los adjuntos llegan al agente.
- **0.7.7 — Claude Code: modelo, esfuerzo y modos**
  - **Listo cuando:** el menú muestra los modelos y niveles reales de Claude Code.
- **0.7.8 — Claude Code: continuidad y rewind**
  - Reanudar la sesión tras reiniciar el daemon y empezar un contexto nuevo después de un rewind.
  - **Listo cuando:** cerrar y reabrir la app continúa la conversación con Claude Code.
- **0.7.9 — Prueba con tres proveedores**
  - **Listo cuando:** el punto 2 de la lista E2E pasa con dos proveedores distintos y Claude Code completa un turno real.

## Serie 0.8 — Antigravity, Muse Code y primer inicio

- **0.8.0 — Crate ACP compartido**
  - Extraer la parte ACP de `providers/opencode` sin cambiar su comportamiento.
  - **Listo cuando:** las pruebas de OpenCode pasan sin cambios y el crate común tiene las suyas.
- **0.8.1 — Antigravity: turno básico**
  - `providers/antigravity` sobre `agy acp`, con `--process-per-session` si conviene. [verificar]
  - **Listo cuando:** un turno de Antigravity transmite texto y herramientas y se puede cancelar.
- **0.8.2 — Antigravity: resto del Driver**
  - Permisos, preguntas, modelo, esfuerzo, adjuntos, uso y reanudar sesión.
  - **Listo cuando:** Antigravity pasa la misma lista de capacidades que OpenCode.
- **0.8.3 — Muse Code: turno básico**
  - `providers/muse` sobre `muse acp`; si ACP no alcanza, evaluar `muse serve`. [pendiente: ACP o protocolo nativo de Muse] [verificar]
  - **Listo cuando:** un turno de Muse Code transmite y se puede cancelar.
- **0.8.4 — Muse Code: resto del Driver**
  - **Listo cuando:** Muse Code pasa la misma lista de capacidades que OpenCode.
- **0.8.5 — Detección de agentes**
  - El daemon detecta qué agentes están instalados y si tienen sesión iniciada.
  - **Listo cuando:** la lista distingue instalado con sesión, instalado sin sesión y no instalado.
- **0.8.6 — Conectar un agente**
  - Mostrar el comando oficial de instalación completo antes de ejecutarlo; iniciar el flujo de inicio de sesión del propio agente, sin manejar contraseñas ni tokens.
  - **Diseño:** `design/blocks/connect.elyx`; `design/screens/connect.elyx`.
  - **Listo cuando:** se puede instalar e iniciar sesión en un agente desde la app, y un fallo de instalación se explica.
- **0.8.7 — Primer inicio y nueva tarea**
  - Pantalla de bienvenida y nueva tarea con el proyecto elegido dentro del composer y lo que te necesita debajo.
  - Menú de proyecto con agregar carpeta y quitar proyecto.
  - **Diseño:** `design/blocks/home.elyx`, `menu.elyx`; `design/screens/first-run.elyx`, `home.elyx`, `project-menu.elyx`.
  - **Listo cuando:** una instalación nueva llega a un primer chat sin usar la terminal.
- **0.8.8 — Estructura de Ajustes**
  - Ajustes ocupan el lugar de la sidebar: General, Apariencia y Proveedores; `⌘,` los abre.
  - **Diseño:** `design/blocks/settings-pages.elyx`, `settings-details.elyx`, `design/components/setting.elyx`; `design/screens/settings.elyx`, `settings-all.elyx`, `settings-details.elyx`.
  - **Listo cuando:** se cambia el tema y se ve el estado de cada proveedor desde Ajustes.
- **0.8.9 — Pruebas reales con cinco agentes**
  - **Listo cuando:** hay una tabla de capacidades por agente (demo aparte) con lo que cada uno informa.

## Serie 0.9 — Chats, adjuntos, cola, búsqueda y comandos

- **0.9.0 — Editor del composer**
  - Selección, copiar, pegar, deshacer/rehacer e IME.
  - **Listo cuando:** se puede editar un borrador largo con teclado y pegar texto con formato de varias líneas.
- **0.9.1 — Gestión de chats**
  - Renombrar, fijar y reordenar chats fijados, desde clic derecho o los puntos al pasar el cursor.
  - **Diseño:** `design/blocks/chats.elyx`; `design/screens/chats.elyx`.
  - **Listo cuando:** nombre, fijado y orden se guardan y se mantienen al reabrir.
- **0.9.2 — Archivar y borrar chats**
  - Archivar sin preguntar, con Deshacer; borrar preguntando y limpiando las referencias de checkpoint. Un chat trabajando debe detenerse antes.
  - **Diseño:** `design/blocks/chats.elyx`; `design/screens/chats.elyx`.
  - **Listo cuando:** borrar un chat no deja referencias `refs/circulo/...` y no toca los archivos del proyecto.
- **0.9.3 — Adjuntos por bytes**
  - Subir y leer bytes de adjuntos por el protocolo; miniaturas fuera del hilo de la interfaz.
  - **Listo cuando:** un adjunto pegado sin ruta se guarda y se muestra; esto también prepara el remoto.
- **0.9.4 — Arrastrar, pegar y ver adjuntos**
  - Soltar en cualquier parte de la conversación, pegar una imagen, validar cada archivo al agregarlo y abrir el visor.
  - **Diseño:** `design/blocks/attach.elyx`; `design/screens/attachments.elyx`.
  - **Listo cuando:** un archivo rechazado se nombra y se deja fuera sin quitar los demás.
- **0.9.5 — Cola editable**
  - Editar, reordenar y enviar ya un mensaje en cola, por id; retenerlo mientras se edita. Guardar la cola en SQLite.
  - **Diseño:** `design/blocks/tray.elyx`; `design/screens/queue.elyx`.
  - **Listo cuando:** la cola sobrevive a un reinicio del daemon.
- **0.9.6 — Redirigir sin cancelar**
  - Usar la redirección nativa donde exista (Codex tiene `turn/steer`); en los demás, mantener cancelar y mostrar «Detener y enviar». [verificar por agente]
  - **Listo cuando:** un mensaje redirigido aparece marcado «Steered» en el punto donde el agente lo leyó.
- **0.9.7 — Búsqueda**
  - `⌘F` dentro del chat, incluidos los pasos plegados; marcas laterales por mensaje del usuario; `⌘K` para sesiones, proyectos y comandos.
  - **Diseño:** `design/blocks/reading.elyx`, `palette.elyx`; `design/screens/reading.elyx`, `palette.elyx`.
  - **Listo cuando:** la búsqueda corre sobre el texto guardado y lleva al turno aunque no esté dibujado.
- **0.9.8 — Tareas del agente y duraciones**
  - Píldora de tareas desde los planes de ACP y de Codex; duración por paso y por turno. [verificar si OpenCode envía planes por ACP]
  - **Diseño:** `design/blocks/tray.elyx`; `design/screens/tasks.elyx`.
  - **Listo cuando:** la píldora aparece solo si el agente informa tareas.
- **0.9.9 — Menús `/` y `@`**
  - `/` lista los comandos del agente y las skills locales.
  - `@` abre un menú con secciones agrupadas, en este orden: **Agentes y modelos**, **Archivos** y **Chats**. Los archivos y carpetas del proyecto respetan `.gitignore`; un chat entra como resumen. La sección **Bots** se suma en 1.2.6.
  - Carlos decidió que `@` sirve para etiquetar, como se etiqueta a una persona: otro agente o modelo, y más adelante un bot. Por eso los agentes y modelos van primero. [pendiente: orden exacto de las secciones y si al escribir `@` sin texto se muestran todas o solo Agentes y modelos]
  - Lo elegido queda como chip. Etiquetar un agente o modelo con `@` queda preparado, pero la segunda opinión llega en 1.6.0.
  - **Diseño:** `design/blocks/command.elyx`; `design/screens/commands.elyx`.
  - **Listo cuando:** el driver de OpenCode lee `available_commands_update`, `@` muestra las secciones agrupadas y los chips se borran enteros.

## Serie 0.10 — Cambios, panel lateral, worktrees y terminal

- **0.10.0 — Diffs en Git**
  - Calcular archivos y líneas cambiadas entre checkpoints.
  - **Listo cuando:** hay pruebas con un repositorio temporal para cambios, altas y bajas.
- **0.10.1 — Tarjeta de archivos cambiados y panel de cambios**
  - **Diseño:** `design/blocks/turn.elyx`, `side-panel.elyx`; `design/screens/session.elyx`, `changes.elyx`.
  - **Listo cuando:** cada turno terminado muestra sus archivos y Revisar abre el diff al lado, con la conversación usable.
- **0.10.2 — Panel de archivos**
  - Carpeta del proyecto con los archivos tocados marcados; abrir ahí los adjuntos de texto.
  - **Diseño:** `design/blocks/side-panel.elyx`; `design/screens/panel-files.elyx`.
  - **Listo cuando:** el panel abre y cierra sin cambiar el ancho de lectura.
- **0.10.3 — Worktrees en Git y core**
  - Crear, listar y quitar worktrees, partiendo de una captura que incluya cambios sin commit.
  - **Listo cuando:** un worktree nuevo contiene el estado actual de la carpeta.
- **0.10.4 — Sesión en un worktree**
  - Elegir worktree nuevo al crear una sesión; checkpoints y rewind funcionan dentro de él.
  - **Listo cuando:** dos sesiones del mismo proyecto trabajan sin pisarse.
- **0.10.5 — Avisos de conflicto**
  - Avisar si dos sesiones editan la misma carpeta y antes de un rewind que afecte a otra sesión.
  - **Listo cuando:** el rewind nunca deshace en silencio el trabajo de otra sesión.
- **0.10.6 — Preparar worktrees por proyecto**
  - Comando inicial y archivos ignorados que se copian; Probar crea uno, lo ejecuta y lo borra.
  - **Diseño:** `design/blocks/settings-details.elyx`; `design/screens/settings-details.elyx`.
  - **Listo cuando:** un worktree nuevo queda listo para trabajar en un proyecto con dependencias instaladas.
- **0.10.7 — Limpieza de worktrees**
  - Quitar los ya integrados y sin cambios pendientes; mostrar el espacio de los que quedan.
  - **Listo cuando:** nunca se borra un worktree con cambios sin integrar.
- **0.10.8 — Terminal en el daemon**
  - Servicio de pseudoterminal en el daemon y mensajes de protocolo. La interfaz nunca lanza procesos.
  - **Listo cuando:** una shell corre en la carpeta del proyecto y se cierra sin procesos huérfanos.
- **0.10.9 — Panel de terminal**
  - Panel bajo la conversación con una pestaña por shell y búsqueda en su historial.
  - **Diseño:** `design/blocks/terminal.elyx`; `design/screens/panel-terminal.elyx`.
  - **Listo cuando:** la terminal conserva el ancho de la conversación con el panel lateral abierto.

## Serie 0.11 — MCP local y orquestación de solo lectura

- **0.11.0 — Servidores MCP por sesión en el Driver**
  - Implementarlo en los agentes ACP (OpenCode envía hoy `mcpServers: []`).
  - **Listo cuando:** un agente ACP ve el servidor MCP que le pasa Círculo.
- **0.11.1 — MCP en Codex y Claude Code**
  - Según la documentación oficial de cada uno. [verificar]
  - **Listo cuando:** ambos ven el servidor MCP de Círculo.
- **0.11.2 — Servidor MCP local**
  - En el daemon, con un token por sesión; herramientas: listar roles, iniciar, leer estado, esperar, enviar mensaje y detener.
  - **Listo cuando:** un agente solo ve y detiene sus propios hijos.
- **0.11.3 — Sesiones hijas**
  - Guardar la relación con la sesión principal y mostrar el enlace de vuelta.
  - **Diseño:** `design/blocks/agents.elyx`; `design/screens/agents.elyx`.
  - **Listo cuando:** un hijo no aparece en la sidebar y su sesión principal habla por él.
- **0.11.4 — Rol Explore**
  - Solo lectura, aplicado por el core y no por el prompt.
  - **Listo cuando:** un hijo Explore no puede editar ni ejecutar comandos que cambien archivos.
- **0.11.5 — Aprobación y límites**
  - Pedir aprobación la primera vez, con cada trabajo y su modelo; límites de cantidad, gasto y profundidad.
  - **Diseño:** `design/screens/agents.elyx`, `settings-all.elyx`.
  - **Listo cuando:** no se crean nietos por defecto y el agente nunca elige solo un modelo.
- **0.11.6 — Píldora de agentes**
  - Lista cada trabajo con rol, modelo, estado y tiempo; lo que te necesita va primero y en coral.
  - **Diseño:** `design/blocks/agents.elyx`, `tray.elyx`.
  - **Listo cuando:** la píldora y la fila de la sidebar se ponen coral cuando un hijo espera respuesta.
- **0.11.7 — Preguntas de los hijos**
  - Llegan al chat principal; un hijo nunca tiene más permisos que quien lo creó.
  - **Listo cuando:** se responde a un hijo sin abrir su chat.
- **0.11.8 — Detener y fallos**
  - Detener el turno principal detiene a sus hijos; un fallo se reintenta una vez o pasa al modelo de «Cualquier otra cosa»; mostrar los subagentes propios del agente.
  - **Diseño:** `design/screens/followups.elyx`.
  - **Listo cuando:** salir de la app no deja hijos corriendo.
- **0.11.9 — Roles en Ajustes y prueba real**
  - **Diseño:** `design/screens/settings-all.elyx`, `settings-details.elyx`.
  - **Listo cuando:** Antigravity reparte trabajos de lectura a DeepSeek (OpenCode) y Muse Code en paralelo y junta las respuestas.

## Serie 0.12 — Orquestación con edición, plan compartido, límites y continuidad

- **0.12.0 — Rol Build**
  - Cada hijo que edita trabaja en su propio worktree.
  - **Listo cuando:** la carpeta del usuario no cambia mientras trabajan los hijos.
- **0.12.1 — Rol Review y devoluciones**
  - El orquestador revisa y devuelve lo que no alcanza al mismo hijo y worktree.
  - **Listo cuando:** una devolución continúa en el mismo worktree.
- **0.12.2 — Prueba conjunta**
  - Unir el trabajo aceptado en un worktree de prueba y correr las comprobaciones ahí.
  - **Listo cuando:** el resultado de cada comprobación queda registrado.
- **0.12.3 — Datos del core**
  - Líneas cambiadas y solapamientos calculados por el core.
  - **Listo cuando:** la tarjeta muestra datos del core y no solo palabras del orquestador.
- **0.12.4 — Tarjeta de propuesta**
  - Revisar por agente, dejar uno fuera o pedir cambios; dejar uno fuera repite la prueba.
  - **Diseño:** `design/blocks/join.elyx`; `design/screens/join.elyx`.
  - **Listo cuando:** solo la respuesta del usuario hace que el core aplique cambios.
- **0.12.5 — Integrar y deshacer**
  - Checkpoint previo y cambios sin commit en la carpeta; rewind los deshace. Nunca hace commit.
  - **Listo cuando:** un rewind devuelve la carpeta al estado anterior a integrar.
- **0.12.6 — Carpeta cambiada y «Ahora no»**
  - Si la carpeta cambió, repetir la prueba encima sin sobrescribir; «Ahora no» conserva los worktrees y la píldora violeta.
  - **Diseño:** `design/screens/followups.elyx`.
  - **Listo cuando:** ningún cambio del usuario se pierde al integrar.
- **0.12.7 — Plan compartido**
  - Un plan en Markdown por proyecto; herramientas MCP para leerlo y marcar tareas, limitadas a ese proyecto; vista en el panel lateral.
  - **Listo cuando:** un hijo marca una tarea y el cambio se ve en la app.
- **0.12.8 — Límites y errores**
  - Cada driver distingue límite de suscripción, sesión cerrada, contexto lleno, sin red y carpeta perdida; avisos con como máximo dos salidas y reintento. [verificar qué informa cada agente]
  - **Diseño:** `design/blocks/tray.elyx`; `design/screens/limits.elyx`, `error.elyx`.
  - **Listo cuando:** cada caso muestra su aviso y el mensaje escrito no se pierde.
- **0.12.9 — Esperas y contexto lleno**
  - Temporizador para continuar cuando termine un límite; reubicar un proyecto cuya carpeta se perdió; compactar o abrir un chat desde un resumen si el agente lo permite. [verificar]
  - **Listo cuando:** «Continuar a las…» envía el mensaje cuando corresponde.

## Serie 0.13 — Continuidad, sistema, memoria y cierre técnico

- **0.13.0 — Daemon activo con la ventana cerrada**
  - Cerrar la ventana no detiene los agentes; desconectar un cliente no cancela su turno. [pendiente: confirmar que los agentes siguen al cerrar la ventana]
  - **Listo cuando:** un turno largo termina con la ventana cerrada y se ve al reabrir.
- **0.13.1 — Turnos interrumpidos**
  - Detectar un agente caído a mitad de turno, guardar checkpoint y marcar el turno como interrumpido. Al volver, preguntar: **Reanudar** o **Dejar así**. Nunca se reanuda solo (decisión de Carlos), porque el agente pudo dejar cambios a medias.
  - **Listo cuando:** un turno interrumpido queda marcado, nada se reanuda sin la confirmación del usuario y reanudar no pierde lo hecho.
- **0.13.2 — Notificaciones y Dock**
  - Avisos cuando un chat termina, falla o te necesita, con el nombre del chat; contador del Dock.
  - **Diseño:** `design/blocks/system.elyx`; `design/screens/system.elyx`; `design/screens/settings-all.elyx`.
  - **Listo cuando:** hacer clic en un aviso abre ese chat.
- **0.13.3 — Ícono de la barra de menús**
  - Estados: tranquilo, trabajando, te necesita, terminado, falló y ausente, por forma. GPUI 0.2.2 no mostró barra de menús; probar `NSStatusItem` con `objc2` o `tray-icon`. [verificar]
  - **Diseño:** `design/blocks/menubar.elyx`; `design/assets/menubar/`; `design/screens/menubar.elyx`.
  - **Listo cuando:** el ícono cambia de estado y no gasta CPU cuando nada se mueve.
- **0.13.4 — Lista de la barra de menús**
  - Lo que te necesita primero, chats por proyecto, Nueva tarea y Abrir Círculo; salir desde ahí cierra también los agentes.
  - **Diseño:** `design/blocks/menubar.elyx`; `design/screens/menubar.elyx`.
  - **Listo cuando:** la lista muestra el estado de todas las sesiones.
- **0.13.5 — Ajustes restantes de la 1.0**
  - Atajos, Notificaciones, barra de menús, Permisos, Proyectos y Acerca de.
  - **Diseño:** `design/blocks/settings-pages.elyx`, `settings-details.elyx`; `design/screens/settings-all.elyx`, `settings-details.elyx`.
  - **Listo cuando:** cada sección existe y guarda sus valores.
- **0.13.6 — Memoria interna al estilo de Etch**
  - Carlos eligió Etch ([francogalfre/etch](https://github.com/francogalfre/etch), MIT, escrito en Blood), implementado por dentro de Círculo. Engram se evaluó y se descartó.
  - Crear el crate `crates/memory`, propiedad del core, y reimplementar en Rust el destilado por reglas de Etch: objetivo, arreglo, preferencia y decisión. Sin proceso aparte.
  - Guardar la atribución MIT de Etch en el crate y en los avisos de la app.
  - Respaldo: incluir el binario `etch` como proceso auxiliar solo si la reimplementación no alcanza. [verificar si hay binario para Intel o universal]
  - **Listo cuando:** el crate guarda y lee recuerdos de prueba en SQLite y el aviso de licencia de Etch está incluido.
- **0.13.7 — Captura desde el daemon**
  - El daemon registra los eventos de cada sesión de cualquier agente (OpenCode con DeepSeek, Claude Code, Codex, Antigravity y Muse Code), sin depender de hooks de cada CLI.
  - Al cerrar cada turno, aplicar las reglas de destilado sin usar ningún modelo.
  - **Listo cuando:** un turno de cada proveedor instalado deja sus eventos registrados y los recuerdos esperados.
- **0.13.8 — Índice al iniciar y herramientas de memoria**
  - Al empezar una sesión, o después de compactar, agregar al agente un índice corto con lo más relevante del proyecto.
  - Ofrecer buscar y guardar memoria mediante el MCP propio de Círculo, limitado al proyecto de la sesión.
  - **Listo cuando:** un agente de cualquier proveedor recibe el índice y puede buscar y guardar memoria por MCP.
- **0.13.9 — Cuidado de la memoria y extensiones locales**
  - Ocultar claves y tokens antes de guardar; diarios de 7 días; decisiones reemplazadas marcadas sin borrar el historial.
  - Ligar cada recuerdo al turno que lo produjo; al rebobinar o borrar un chat, sus recuerdos quedan como reemplazados.
  - Interruptor para apagar la memoria por proyecto. Si la memoria falla, el agente sigue trabajando.
  - Mostrar skills y servidores MCP locales que ya tiene cada agente, sin instalar desde registros.
  - **Diseño:** `design/blocks/extensions.elyx`; `design/screens/extensions.elyx`.
  - **Listo cuando:** pruebas con datos ficticios muestran que no se guardan secretos, un rewind marca como reemplazados sus recuerdos y la lista local coincide con las carpetas de cada agente.
- **0.13.10 — Abrir al iniciar sesión**
  - Interruptor en Ajustes generales para abrir Círculo al iniciar sesión en el Mac. Depende de los ajustes de 0.13.5.
  - [pendiente: valor inicial del interruptor] [verificar cómo registrar la app para abrirla al iniciar sesión en macOS]
  - **Diseño:** `design/blocks/settings-pages.elyx`; `design/components/setting.elyx`; `design/screens/settings.elyx`.
  - **Listo cuando:** con el interruptor activado, Círculo se abre al iniciar sesión en el Mac; con el interruptor desactivado, no se abre.

## Serie 0.14 — Cierre de la 1.0.0

- **0.14.0 — Rendimiento**
  - Optimizar chats largos y medir arranque, apertura de chat, escritura, scroll y memoria contra la línea base de 0.5.0; fijar umbrales propios.
  - **Listo cuando:** las medidas quedan registradas y cumplen los umbrales acordados. [pendiente: umbrales]
- **0.14.1 — Limpieza de datos**
  - Adjuntos huérfanos y referencias de checkpoint antiguas.
  - **Listo cuando:** la limpieza no borra nada que use una sesión existente.
- **0.14.2 — Revisión visual completa**
  - Todas las pantallas de la 1.0 en claro y oscuro, ventana angosta, contraste y teclado.
  - **Listo cuando:** la lista de diferencias está vacía o explicada.
- **0.14.3 — Pruebas reales**
  - Los cinco CLIs, con continuidad y rewind, en Apple silicon y en Intel.
  - **Listo cuando:** la lista E2E pasa con cada agente instalado.
- **0.14.4 — Seguridad**
  - Daemon solo en loopback, tokens MCP por sesión, terminales y procesos huérfanos.
  - **Listo cuando:** no queda ningún proceso al salir.
- **0.14.5 — Paquete universal de macOS**
  - App universal con Apple silicon e Intel (decisión de Carlos), firmada y notarizada. Linux y Windows quedan para después de la 1.0.
  - Comprobar GPUI y Metal en Intel. [verificar]
  - **Listo cuando:** el mismo paquete abre en un Mac con Apple silicon y en el MacBook Intel con chip T1 de Carlos, sin advertencias.
- **0.14.6 — Aviso de versiones nuevas**
  - Instalar solo cuando no haya turnos activos. [pendiente: canal de distribución]
  - **Listo cuando:** una actualización nunca corta un turno.
- **0.14.7 — Actualización automática**
  - Interruptor «Update by itself» en Ajustes generales: con la opción activada, instalar la actualización al salir de Círculo, nunca en medio de un turno. Continúa el aviso de versiones nuevas de 0.14.6.
  - [pendiente: canal de distribución y valor inicial del interruptor] [verificar el mecanismo para descargar e instalar actualizaciones]
  - **Diseño:** `design/blocks/settings-pages.elyx`; `design/screens/settings.elyx`.
  - **Listo cuando:** con la opción activada, la actualización se instala al salir sin cortar ningún turno; con la opción desactivada, no se instala sola.
- **0.14.8 — Lista E2E ampliada**
  - Varios proveedores, orquestación, worktrees, memoria, barra de menús y cierre.
  - **Listo cuando:** todos los puntos pasan.
- **0.14.9 — Uso real**
  - Carlos usa Círculo unos días para trabajo real y se corrige lo que aparezca.
  - **Listo cuando:** no quedan errores que impidan usarlo a diario.
- **0.14.10 — Documentación final**
  - Documentos al día con la app real, funciones congeladas y notas de versión.
  - **Listo cuando:** README, PRD, `docs/ui.md` y `memory.md` describen la 1.0.
- **1.0.0 — Publicar**
  - **Listo cuando:** el tag `v1.0.0` y el paquete están publicados.

---

# De 1.1 a 2.0.0

Orden por dependencia: primero lo que ordena la sidebar (workspaces), después lo que se apoya en ello (bots), luego extensiones, perfil y funciones de sesiones; al final lo que necesita daemon permanente, remoto o permisos sensibles.

## Serie 1.1 — Workspaces

- **1.1.0 — Datos de workspaces**
  - Tabla de workspaces (nombre, ícono, orden), su id en cada proyecto y en chats sin proyecto, y un primer workspace creado por la migración.
  - **Listo cuando:** la migración conserva todos los proyectos y chats.
- **1.1.1 — Carpetas en la sidebar**
  - Sección sobre los bots, dos carpetas por fila, con papeles según la cantidad de chats y el estado en el papel del frente.
  - **Diseño:** `design/blocks/workspace.elyx`; `design/assets/workspaces/`, `folder/`; `design/screens/workspaces.elyx`.
  - **Listo cuando:** cada carpeta dice una sola cosa: quién te necesita, cuántos trabajan o cuántos chats tiene.
- **1.1.2 — Crear, editar y borrar**
  - Formulario con nombre, uno de 24 íconos y proyectos; borrar pregunta adónde van sus proyectos; el último no se borra.
  - **Diseño:** `design/blocks/workspace.elyx`.
  - **Listo cuando:** ningún proyecto queda sin workspace.
- **1.1.3 — Mover proyectos**
  - Clic derecho o arrastrar sobre una carpeta; los chats siguen al proyecto y los que corren siguen corriendo.
  - **Listo cuando:** mover un proyecto no interrumpe un turno.
- **1.1.4 — Cambiar de workspace**
  - Clic, Control + número (configurable) o deslizar sobre la sidebar; cambia proyectos, chats, recientes y lo que ofrece Nueva tarea.
  - **Listo cuando:** la búsqueda mira todos los workspaces, con el actual primero.
- **1.1.5 — Más de cuatro**
  - Los primeros cuatro quedan a la vista y una línea guarda el resto; el actual siempre se ve; bajo 700 de alto quedan dos.
  - **Diseño:** `design/screens/many-workspaces.elyx`.
  - **Listo cuando:** la línea toma el estado de los workspaces ocultos.
- **1.1.6 — Alcance de la búsqueda y avisos**
  - **Listo cuando:** los avisos llegan de todos los workspaces.
- **1.1.7 — Barra de menús por workspace**
  - Agrupar la lista por workspace y elegir cuáles se muestran.
  - **Diseño:** `design/blocks/menubar.elyx`; `design/screens/menubar.elyx`.
  - **Listo cuando:** la lista respeta el orden de los workspaces.
- **1.1.8 — Plan compartido y memoria por workspace**
  - [pendiente: ¿el plan y la memoria se separan por workspace o siguen por proyecto?] La memoria por workspace se retoma en 1.7.4.
  - **Listo cuando:** la regla elegida está aplicada y documentada.
- **1.1.9 — Revisión de workspaces**
  - **Listo cuando:** las pantallas de workspaces coinciden con el diseño en ambos temas.

## Serie 1.2 — Base de los bots

- **1.2.0 — Vista de solo lectura**
  - El core entrega a un bot cualquier sesión, con partes en vivo, sin poder escribir.
  - **Listo cuando:** un bot no puede editar, ejecutar comandos ni enviar a una sesión, aunque el prompt se lo pida.
- **1.2.1 — Entidad bot**
  - Rol, prompt, acceso, disparadores, modelo y conversación propia.
  - **Listo cuando:** los bots se guardan y se reabren.
- **1.2.2 — Chief**
  - Se crea en el primer inicio; lee todos los chats y abre con lo que te necesita.
  - **Diseño:** `design/screens/bot-chief.elyx`.
  - **Listo cuando:** Chief responde con enlaces a los chats que usó.
- **1.2.3 — Bots en la sidebar**
  - Formas con un ojo, cinco por fila, Chief primero; plegar la sección.
  - **Diseño:** `design/blocks/bot.elyx`; `design/assets/bots/`; `design/screens/bots.elyx`, `bots-hidden.elyx`.
  - **Listo cuando:** la sección plegada sigue avisando cuando un bot te necesita.
- **1.2.4 — Chat con un bot**
  - Respuestas para ti; propuestas de mensaje que tú envías, editas o descartas.
  - **Diseño:** `design/screens/bot-chat.elyx`.
  - **Listo cuando:** el agente nunca recibe una respuesta del bot sin tu acción.
- **1.2.5 — Crear y editar bots**
  - Nombre, forma, modelo, prompt, qué lee y cuándo trabaja; probar el prompt antes de guardar.
  - **Diseño:** `design/screens/bot-new.elyx`.
  - **Listo cuando:** el formulario avisa a qué proveedor va lo que el bot lee.
- **1.2.6 — Bots por `@`**
  - Sumar la sección **Bots** al menú `@` de 0.9.9, junto a Agentes y modelos, como decidió Carlos. El diseño los muestra con `/` (`bot-mention.elyx`); se actualiza el diseño o se anota la diferencia. [pendiente: posición de la sección Bots dentro del menú `@`]
  - **Diseño:** `design/screens/bot-mention.elyx`, `commands.elyx`.
  - **Listo cuando:** solo aparecen los bots que pueden leer ese chat.
- **1.2.7 — Disparadores y límites**
  - Al terminar o fallar un turno, o cuando un agente te necesita; tope de ejecuciones automáticas y gasto diario; dos bots no se despiertan entre sí.
  - **Listo cuando:** un bot en su límite diario queda tenue hasta medianoche.
- **1.2.8 — Borrar y recuperar**
  - Borrados en Ajustes durante 30 días; Chief no vence.
  - **Diseño:** `design/blocks/extensions.elyx`.
  - **Listo cuando:** un bot recuperado vuelve con su conversación.
- **1.2.9 — Ajustes de bots**
  - Pausar todos, límites diarios y herramientas MCP cerradas a bots por defecto.
  - **Diseño:** `design/screens/settings-all.elyx`.
  - **Listo cuando:** el interruptor general detiene todos los bots.

## Serie 1.3 — Bots por workspace y trabajo en segundo plano

- **1.3.0 — Bots limitados a un workspace**
  - El formulario ofrece «Este workspace».
  - **Listo cuando:** un bot de trabajo no lee chats personales.
- **1.3.1 — Qué bots leen un chat**
  - La cabecera del chat muestra qué bots pueden leerlo.
  - **Listo cuando:** la lista cambia al mover el proyecto de workspace.
- **1.3.2 — Texto no confiable**
  - Tratar lo que hay en los chats como no confiable; enviar siempre queda en manos del usuario.
  - **Listo cuando:** una instrucción escondida en un chat no hace que un bot envíe nada.
- **1.3.3 — Programador en el core**
  - Horarios guardados y ejecuciones perdidas mientras el Mac dormía.
  - **Listo cuando:** una ejecución vencida corre al despertar si no pasó demasiado tiempo. [pendiente: límite de atraso]
- **1.3.4 — Bots programados**
  - **Listo cuando:** un bot trabaja en el horario elegido dentro de sus límites diarios.
- **1.3.5 — Tareas programadas**
  - Crear una tarea con horario y prompt para un agente y proyecto.
  - **Listo cuando:** la tarea abre una sesión nueva a su hora.
- **1.3.6 — Horarios en lenguaje natural**
  - Interpretar frases como «cada día hábil a las 9». Idea de Diri, reimplementada.
  - **Listo cuando:** la app muestra el horario interpretado antes de guardarlo.
- **1.3.7 — Despertar el Mac**
  - [verificar] mecanismo permitido por macOS.
  - **Listo cuando:** una tarea corre a su hora con el Mac dormido, si el usuario lo permite.
- **1.3.8 — Historial de ejecuciones**
  - **Listo cuando:** cada ejecución enlaza a su sesión.
- **1.3.9 — Revisión**
  - **Listo cuando:** bots y tareas programadas respetan límites y pausas.

## Serie 1.4 — Skills, servidores MCP y plugins

- **1.4.0 — Skills encontradas**
  - Leer las carpetas de cada agente y vigilar cambios; la carpeta es la verdad. [verificar rutas por versión]
  - **Diseño:** `design/blocks/extensions.elyx`; `design/screens/extensions.elyx`.
  - **Listo cuando:** la lista se actualiza al cambiar una carpeta.
- **1.4.1 — Skills por proyecto y por agente**
  - Pestañas de todo y de cada proyecto; marcas de qué agentes ven cada skill.
  - **Listo cuando:** una skill repetida dice cuál gana.
- **1.4.2 — Compartir skills**
  - Enlazar en vez de copiar.
  - **Listo cuando:** hay un solo texto compartido.
- **1.4.3 — Buscar e instalar skills**
  - Buscar en skills.sh o por dirección de GitHub; listar archivos y marcar scripts antes de instalar. [verificar si hay API o hay que usar el comando]
  - **Listo cuando:** nada se instala sin mostrar sus archivos.
- **1.4.4 — Servidores MCP existentes**
  - Leer los de cada agente, propios y por proyecto. [verificar rutas]
  - **Listo cuando:** la lista coincide con la configuración de cada agente.
- **1.4.5 — MCP de Círculo para todos**
  - Una sola puerta: el core se conecta y cada agente los ve por el MCP local.
  - **Listo cuando:** un inicio de sesión sirve a todos los agentes.
- **1.4.6 — OAuth de MCP**
  - Según la especificación de autorización de MCP; tokens en el Llavero. [verificar librería Rust mantenida]
  - **Listo cuando:** un servidor con OAuth se conecta sin guardar tokens en SQLite.
- **1.4.7 — Buscar servidores MCP**
  - Registro oficial, todavía en vista previa. [verificar]
  - **Listo cuando:** un servidor que viene con un repositorio solo corre tras aprobar su comando.
- **1.4.8 — Plugins**
  - Formato de plugins de Claude Code y marketplaces; skills, MCP y comandos sirven a todos; lo exclusivo de Claude Code se indica.
  - **Listo cuando:** instalar en Claude Code pasa por su propio comando `claude plugin`.
- **1.4.9 — `/` completo**
  - Skills, servidores MCP, bots y comandos del agente.
  - **Diseño:** `design/screens/commands.elyx`.
  - **Listo cuando:** el menú dice que un bot te responde a ti, no al agente.
- **1.4.10 — Crear skills a mano**
  - Formulario «New skill» con nombre, cuándo usar la skill y qué hacer; también permite soltar una carpeta que tenga `SKILL.md`. Editar una skill abre el mismo formulario.
  - Elegir quién puede usarla (por ejemplo, agentes y bots; los bots solo pueden leer con ella) y dónde está disponible: todos los proyectos o un proyecto, donde se comparte por el repositorio.
  - Guardar la skill como carpeta, porque la carpeta es la verdad (1.4.0). [verificar cómo se aplica la elección de quién puede usar la skill]
  - **Diseño:** `design/blocks/settings-details.elyx`; `design/screens/settings-details.elyx` (`settingsSkill`).
  - **Listo cuando:** una skill creada desde el formulario o desde una carpeta aparece en la lista de skills del alcance elegido y se puede abrir para editarla.
- **1.4.11 — Agregar servidores MCP a mano**
  - Formulario «New server» con nombre y tipo de conexión: un comando en este Mac o una dirección. Con una dirección se usa una URL y un inicio de sesión (1.4.6).
  - Advertir que el servidor corre en este Mac con los permisos del usuario y que solo debe agregar servidores de confianza.
  - Probar el servidor antes de agregarlo, mostrar cuántas herramientas tiene y cuántas son de solo lectura, y permitir probar de nuevo. Guardar las variables en el Llavero de macOS; Círculo no vuelve a mostrar sus valores.
  - **Diseño:** `design/blocks/settings-details.elyx`; `design/screens/settings-details.elyx` (`settingsServer`).
  - **Listo cuando:** un servidor agregado a mano por comando o por dirección aparece en la lista después de probarlo, y sus variables están en el Llavero y no en SQLite.
- **1.4.12 — Personalizar atajos**
  - En Ajustes → Atajos, hacer clic en un atajo y presionar las teclas nuevas. Si la combinación ya está en uso, indicar qué acción la usa antes de moverla.
  - Completa la sección de atajos de 0.13.5. [verificar cómo se combinan estos atajos con los atajos configurables de workspaces de 1.1.4]
  - **Diseño:** `design/blocks/settings-details.elyx`; `design/screens/settings-details.elyx` (`settingsKeys`).
  - **Listo cuando:** el atajo editado funciona con las teclas nuevas, se guarda en Ajustes y una combinación ocupada indica qué acción la usa antes de cambiarse.

## Serie 1.5 — Perfil y estadísticas

- **1.5.0 — Totales por día**
  - Guardar uso por día aparte de los turnos, con la zona horaria del Mac.
  - **Listo cuando:** borrar un chat conserva su conteo sin su texto.
- **1.5.1 — Pie de la sidebar**
  - Foto y nombre a la izquierda, Ajustes a la derecha.
  - **Diseño:** `design/blocks/profile.elyx`.
  - **Listo cuando:** sin foto se ven las iniciales.
- **1.5.2 — Pantalla de perfil**
  - **Diseño:** `design/screens/profile.elyx`.
  - **Listo cuando:** el perfil abre desde el pie.
- **1.5.3 — El año en cuadros**
  - Un cuadro por día, por tokens, turnos o archivos cambiados, en escala de grises.
  - **Diseño:** `design/assets/profile/year.svg`.
  - **Listo cuando:** pasar el cursor da los números y un clic muestra los chats del día.
- **1.5.4 — Totales, proyectos y modelos**
  - **Listo cuando:** un agente sin datos de uso cuenta turnos y lo dice.
- **1.5.5 — Editor de perfil**
  - Foto recortada y guardada pequeña en `~/.circulo`.
  - **Listo cuando:** la foto nunca se envía.
- **1.5.6 — Copiar como imagen**
  - Sin nombres de proyectos.
  - **Listo cuando:** la imagen no revela trabajo.
- **1.5.7 — Nombre para agentes y bots**
  - Solo si el usuario lo permite.
  - **Listo cuando:** por defecto el nombre no sale del Mac.
- **1.5.8 — Uso del plan**
  - Mostrar solo cuando el agente lo informa.
  - **Diseño:** `design/screens/settings-details.elyx`.
  - **Listo cuando:** no aparece ningún dato inventado.
- **1.5.9 — Revisión del perfil**
  - **Listo cuando:** coincide con el diseño en ambos temas.

## Serie 1.6 — Sesiones: segunda opinión, vista general e importación

- **1.6.0 — Segunda opinión**
  - Se pide etiquetando con `@` a otro agente o modelo, como se etiqueta a una persona (decisión de Carlos), desde la sección **Agentes y modelos** del menú `@` de 0.9.9.
  - El agente etiquetado revisa en modo solo lectura, sobre la orquestación, y responde en el mismo chat.
  - **Listo cuando:** `@` seguido del agente o modelo pide la segunda opinión y la respuesta aparece en el mismo chat, marcada como de ese agente.
- **1.6.1 — Preguntas al margen**
  - Preguntar sin agregar al chat, o bifurcar desde un mensaje. Idea del roadmap de Diri.
  - **Listo cuando:** el chat original no cambia.
- **1.6.2 — Posponer y archivar terminados**
  - Posponer un chat hasta una hora; vuelve antes si te necesita.
  - **Listo cuando:** el chat vuelve a tiempo.
- **1.6.3 — Dividir la ventana**
  - Dos o más sesiones lado a lado. [pendiente: ¿entra en 2.0?]
  - **Listo cuando:** cada parte conserva su propio composer.
- **1.6.4 — Vista general de sesiones**
  - Todas las sesiones por proyecto, con estado en vivo. Idea de Diri (`⌥⌘-`).
  - **Listo cuando:** abrir una sesión desde la vista la muestra en la ventana.
- **1.6.5 — Importar conversaciones de los CLIs**
  - Historiales de Claude Code, Codex y OpenCode, solo lectura. [verificar formatos]
  - **Listo cuando:** importar no modifica los archivos originales.
- **1.6.6 — Importar desde Zeron u otras apps**
  - [pendiente: desde qué apps] [verificar formatos]
  - **Listo cuando:** los chats importados quedan en su proyecto.
- **1.6.7 — Historial de sesiones**
  - Sesiones pasadas por fecha, incluidas archivadas.
  - **Listo cuando:** se abre cualquier sesión antigua desde el historial.
- **1.6.8 — Comentarios en líneas del diff**
  - Comentar líneas y agregarlos al prompt.
  - **Listo cuando:** el comentario llega con archivo y números de línea.
- **1.6.9 — Revisión**
  - **Listo cuando:** estas funciones siguen el diseño de estados y atajos.

## Serie 1.7 — Evolución de la memoria (Etch)

Mejoras sobre la memoria interna al estilo de Etch que llega en 0.13.6 a 0.13.9.

- **1.7.0 — Reglas de destilado más finas**
  - Afinar las reglas de objetivo, arreglo, preferencia y decisión con sesiones reales, sin usar un modelo.
  - **Listo cuando:** una prueba con sesiones grabadas mide qué se guarda y qué se descarta.
- **1.7.1 — Decisiones enlazadas**
  - Enlazar cada decisión nueva con la que reemplaza, para ver cómo cambió, sin borrar el historial.
  - **Listo cuando:** desde una decisión vigente se llega a las anteriores.
- **1.7.2 — Búsqueda por significado**
  - Modelo pequeño de embeddings local para buscar por significado en inglés y español, además de la búsqueda por texto. [verificar tamaño, licencia y funcionamiento en Intel]
  - **Listo cuando:** la búsqueda en español encuentra recuerdos relacionados aunque no compartan palabras.
- **1.7.3 — Panel de memoria**
  - Ver, editar, enlazar y olvidar recuerdos por proyecto.
  - **Listo cuando:** se puede corregir o borrar un recuerdo desde la app.
- **1.7.4 — Memoria por workspace**
  - Separar o compartir la memoria entre workspaces según la regla elegida. [pendiente: ¿memoria por proyecto, por workspace o ambas?]
  - **Listo cuando:** la regla elegida está aplicada y documentada.
- **1.7.5 — Memoria de subagentes y bots**
  - **Listo cuando:** un hijo y un bot reciben el índice de memoria de su proyecto.
- **1.7.6 — Exportar e importar memoria**
  - **Listo cuando:** la exportación es legible y no incluye secretos.
- **1.7.7 — Retención y diarios**
  - Diarios de 7 días y olvido de recuerdos viejos o poco usados según una regla visible.
  - **Listo cuando:** la regla se puede cambiar o apagar.
- **1.7.8 — Revisión opcional de sesiones**
  - Revisión opcional de una sesión cerrada para proponer recuerdos, apagada por defecto y sin enviar nada fuera del Mac salvo que Carlos lo decida. [verificar cómo lo hace Etch]
  - **Listo cuando:** la revisión solo corre si el usuario la enciende y sus propuestas se pueden aceptar o descartar.
- **1.7.9 — Medición y revisión**
  - Medir tokens agregados al contexto y aciertos de búsqueda.
  - **Listo cuando:** las medidas quedan registradas y la memoria sigue sin bloquear a ningún agente.

## Serie 1.8 — Más agentes, terminales y actualizaciones

- **1.8.0 — Perfil ACP genérico**
  - Agregar agentes ACP sin un crate por agente. [pendiente: cuáles]
  - **Listo cuando:** un agente ACP nuevo funciona con configuración.
- **1.8.1 — Más agentes**
  - Los que Carlos use. [pendiente]
  - **Listo cuando:** cada uno pasa la lista de capacidades.
- **1.8.2 — Agentes en la terminal**
  - Mostrar si un agente abierto en la terminal trabaja, terminó o te espera.
  - **Listo cuando:** la sidebar refleja su estado.
- **1.8.3 — Actualizaciones en caliente**
  - Actualizar la app sin detener a los agentes. Idea de Diri.
  - **Listo cuando:** una actualización no corta ningún turno.
- **1.8.4 — Linux**
  - Dependencias del sistema en CI y paquete. [pendiente: ¿entra en 2.0?]
  - **Listo cuando:** la app abre en una distribución Linux soportada.
- **1.8.5 — Windows**
  - [pendiente: ¿entra en 2.0?]
  - **Listo cuando:** la app abre en Windows.
- **1.8.6 — Atajos por plataforma**
  - **Listo cuando:** los atajos se muestran según el sistema.
- **1.8.7 — Matemáticas en línea**
  - Diseño en línea de `$…$`, pendiente desde la fase 4.
  - **Listo cuando:** las matemáticas en línea se dibujan dentro del párrafo.
- **1.8.8 — Roles personalizados y nietos**
  - Roles propios y permitir nietos con límites.
  - **Diseño:** `design/screens/settings-details.elyx`.
  - **Listo cuando:** los límites del core siguen aplicando.
- **1.8.9 — Revisión**
  - **Listo cuando:** la suite pasa en cada plataforma soportada.

## Serie 1.9 — Remoto, iPhone y computer use

- **1.9.0 — Contrato de adjuntos remotos**
  - Subida de bytes ya preparada en 0.9.3, revisada para clientes remotos.
  - **Listo cuando:** un cliente remoto envía un adjunto.
- **1.9.1 — Túnel y emparejamiento**
  - Según `docs/remote.md`: QR con clave guardada; el escritorio controla el túnel. [pendiente: tailcat o Tailscale]
  - **Listo cuando:** solo el dispositivo emparejado se conecta.
- **1.9.2 — App de iPhone**
  - Leer, responder y aprobar por el mismo protocolo. [pendiente: SwiftUI u otra opción]
  - **Listo cuando:** se aprueba un permiso desde el iPhone.
- **1.9.3 — Avisos en el iPhone**
  - **Listo cuando:** el teléfono avisa cuando un chat te necesita.
- **1.9.4 — Servidores por SSH**
  - Correr agentes en otra máquina. [verificar]
  - **Listo cuando:** una sesión remota transmite igual que una local.
- **1.9.5 — Mover una sesión**
  - Llevar una sesión en curso a otra máquina con su rama, cambios y conversación.
  - **Listo cuando:** la sesión continúa sin perder contexto.
- **1.9.6 — Disparadores externos**
  - GitHub, Slack, Linear, Sentry o Vercel; suelen necesitar un túnel.
  - **Listo cuando:** un evento firmado inicia una sesión.
- **1.9.7 — Computer use: prueba**
  - Evaluar permisos de macOS y alcance. [pendiente: ¿entra en 2.0?]
  - **Listo cuando:** hay una decisión escrita.
- **1.9.8 — Computer use: pasos revisables**
  - Ver y recorrer cada paso que hizo el agente.
  - **Listo cuando:** cada acción queda registrada y se puede revisar.
- **1.9.9 — Seguridad del remoto**
  - **Listo cuando:** el remoto expone solo el protocolo, nunca los proveedores directamente.

## Serie 1.10 — Cierre de la 2.0.0

- **1.10.0 — Rendimiento**
  - Medir con workspaces, bots y vista general.
  - **Listo cuando:** se cumplen los umbrales acordados.
- **1.10.1 — Revisión visual**
  - Todas las pantallas del rediseño, salvo el carrusel de Instagram.
  - **Listo cuando:** no quedan pantallas del diseño sin construir ni diferencias sin explicar.
- **1.10.2 — Accesibilidad**
  - Contraste, teclado y movimiento reducido.
  - **Listo cuando:** pasa la revisión en ambos temas.
- **1.10.3 — Seguridad y privacidad**
  - Remoto, OAuth, plugins y bots.
  - **Listo cuando:** no hay secretos en SQLite ni en registros.
- **1.10.4 — Pruebas reales**
  - Todos los agentes soportados.
  - **Listo cuando:** la lista E2E ampliada pasa.
- **1.10.5 — Paquetes**
  - macOS y las plataformas aprobadas.
  - **Listo cuando:** cada paquete abre en un equipo limpio.
- **1.10.6 — Migraciones**
  - Desde la 1.0 sin perder datos.
  - **Listo cuando:** una base de la 1.0 se abre sin errores.
- **1.10.7 — Uso real**
  - **Listo cuando:** no quedan errores que impidan el uso diario.
- **1.10.8 — Documentación**
  - **Listo cuando:** todos los documentos describen la 2.0.
- **1.10.9 — Notas de versión**
  - **Listo cuando:** las notas están listas para publicar.
- **2.0.0 — Publicar**
  - **Listo cuando:** el tag `v2.0.0` y los paquetes están publicados.

---

## Decisiones

### Tomadas por Carlos (28 dic 2026)

1. Etiquetar el estado actual de `main` como `v0.4.0` antes del rediseño; todas las series se corrieron un número.
2. Tras una caída, pedir confirmación antes de reanudar un turno.
3. Memoria con Etch, implementada por dentro de Círculo. Engram se evaluó y se descartó.
4. macOS para Apple silicon e Intel, con app universal en la 1.0.
5. Segunda opinión y bots con `@`, como etiquetar a una persona.

### Abiertas

1. [pendiente] ¿La 1.0.0 tiene que reemplazar a Zeron por completo?
2. [pendiente] ¿Los agentes siguen trabajando al cerrar la ventana?
3. [pendiente] Interfaz de Claude Code, y ACP o protocolo nativo para Muse Code.
4. [pendiente] Canal de distribución y umbrales de rendimiento.
5. [pendiente] Alcance de la 2.0: dividir ventana, Linux, Windows, computer use y apps desde las que importar.
6. [pendiente] Menú `@`: orden exacto de las secciones, qué se muestra al escribir solo `@` y dónde va la sección Bots.
7. [pendiente] ¿El plan compartido y la memoria se separan por workspace o siguen por proyecto?
8. [pendiente] Límite de atraso de una tarea programada; qué agentes nuevos sumar; túnel remoto (tailcat o Tailscale); tecnología de la app de iPhone.

## Mapa de diseño a versión

| Diseño | Qué cubre | Versión |
|---|---|---|
| `design/tokens/*` | Colores, espacio, radios, tipografía | 0.5.1 |
| `design/screens/light.elyx` | Tema claro | 0.5.1 |
| `design/blocks/window.elyx`, `screens/solid.elyx` | Ventana, material y respaldo sólido | 0.5.2 |
| `design/components/control.elyx`, `states.elyx`, `row.elyx`, `text.elyx`, `icon.elyx` | Controles y estados | 0.5.3 |
| `design/blocks/sidebar.elyx`, `screens/collapsed.elyx` | Sidebar y sidebar oculta | 0.5.4 |
| `design/blocks/header.elyx` | Cabecera con proyecto y rama | 0.5.5 |
| `design/blocks/turn.elyx`, `conversation.elyx`, `screens/session.elyx`, `steps.elyx`, `working.elyx` | Turno, actividad y línea de tiempo | 0.5.6, 0.5.7 |
| `design/screens/formatting.elyx` | Bloques de respuesta | 0.5.8 |
| `design/blocks/composer.elyx`, `screens/home.elyx` | Composer flotante | 0.6.0; inicio en 0.8.7 |
| `design/blocks/menu.elyx`, `components/effort.elyx`, `screens/model-menu.elyx`, `mode-menu.elyx` | Modelo, esfuerzo y modos | 0.6.1; pestañas por proveedor en 0.7.3 |
| `design/components/context.elyx`, `screens/context.elyx` | Anillo de contexto | 0.6.2 |
| `design/blocks/tray.elyx`, `screens/queue.elyx` | Cola | 0.6.3; edición en 0.9.5 |
| `design/blocks/card.elyx`, `screens/permission.elyx`, `question.elyx`, `rewind.elyx` | Tarjetas | 0.6.4 |
| `design/screens/disconnected.elyx`, `error.elyx` | Desconexión y errores | 0.6.5; reintento en 0.12.8 |
| `design/screens/edges.elyx` | Ventana angosta y carga | 0.6.6 |
| `design/screens/keyboard.elyx` | Teclado | 0.6.7 |
| `design/blocks/brand.elyx`, `system.elyx`, `screens/system.elyx` | Ícono, marca, atajos macOS | 0.6.7, 0.6.8; notificaciones y Dock en 0.13.2 |
| `design/screens/project-menu.elyx` | Menú de proyecto | 0.8.7 |
| `design/blocks/connect.elyx`, `screens/connect.elyx`, `first-run.elyx` | Conectar agentes y primer inicio | 0.8.6, 0.8.7 |
| `design/blocks/settings-pages.elyx`, `settings-details.elyx`, `screens/settings.elyx`, `settings-all.elyx`, `settings-details.elyx` | Ajustes | 0.8.8, 0.10.6, 0.11.9, 0.13.5, 0.13.10, 0.14.7, 1.4.10, 1.4.11, 1.4.12 |
| `design/blocks/chats.elyx`, `screens/chats.elyx` | Gestión de chats | 0.9.1, 0.9.2 |
| `design/blocks/attach.elyx`, `screens/attachments.elyx` | Adjuntos | 0.9.4 |
| `design/blocks/reading.elyx`, `palette.elyx`, `screens/reading.elyx`, `palette.elyx` | Búsqueda | 0.9.7 |
| `design/screens/tasks.elyx` | Tareas del agente | 0.9.8 |
| `design/blocks/command.elyx`, `screens/commands.elyx` | `/` y `@` (secciones agrupadas) | 0.9.9; bots en `@` en 1.2.6; completo en 1.4.9 |
| `design/blocks/side-panel.elyx`, `screens/changes.elyx`, `panel-files.elyx` | Cambios y archivos | 0.10.1, 0.10.2 |
| `design/blocks/terminal.elyx`, `screens/panel-terminal.elyx` | Terminal | 0.10.9 |
| `design/blocks/agents.elyx`, `screens/agents.elyx`, `followups.elyx` | Orquestación | 0.11.3 a 0.11.9, 0.12.6 |
| `design/blocks/join.elyx`, `screens/join.elyx` | Integrar trabajo | 0.12.4 |
| `design/screens/limits.elyx` | Límites | 0.12.8, 0.12.9 |
| `design/blocks/menubar.elyx`, `screens/menubar.elyx` | Barra de menús | 0.13.3, 0.13.4; por workspace en 1.1.7 |
| `design/blocks/extensions.elyx`, `screens/extensions.elyx` | Skills, MCP y plugins | Local en 0.13.9; completo en 1.4 |
| `design/blocks/workspace.elyx`, `screens/workspaces.elyx`, `many-workspaces.elyx` | Workspaces | 1.1 |
| `design/blocks/bot.elyx`, `screens/bots.elyx`, `bots-hidden.elyx`, `bot-chat.elyx`, `bot-chief.elyx`, `bot-new.elyx`, `bot-mention.elyx` | Bots, llamados con `@` | 1.2; por workspace en 1.3 |
| `design/blocks/profile.elyx`, `screens/profile.elyx` | Perfil | 1.5 |
| `design/screens/overview.elyx` | Índice de pantallas | Revisión en 0.6.9, 0.14.2 y 1.10.1 |
| `design/marketing/instagram-recap.elyx` | Carrusel de Instagram | Excluido (marketing) |

## Mapa de funciones a versión

| Función | Versión |
|---|---|
| Tag `v0.4.0` del estado actual | 0.4.0 |
| Rediseño de todo lo existente | 0.5, 0.6 |
| Varios proveedores por sesión | 0.7.0 a 0.7.3 |
| Claude Code | 0.7.4 a 0.7.8 |
| Antigravity y Muse Code | 0.8.0 a 0.8.4 |
| Primer inicio y conectar agentes | 0.8.5 a 0.8.7 |
| Gestión de chats | 0.9.1, 0.9.2 |
| Adjuntos: arrastrar, pegar, visor | 0.9.3, 0.9.4 |
| Cola editable y redirigir sin cancelar | 0.9.5, 0.9.6 |
| `⌘F`, `⌘K`, `/`, `@` con secciones agrupadas | 0.9.7, 0.9.9 |
| Diffs y panel lateral | 0.10.0 a 0.10.2 |
| Worktree por sesión | 0.10.3 a 0.10.7 |
| Terminal | 0.10.8, 0.10.9 |
| MCP y orquestación | 0.11, 0.12.0 a 0.12.6 |
| Plan compartido | 0.12.7 |
| Límites, errores y reintento | 0.12.8, 0.12.9 |
| Daemon activo y reanudar con confirmación | 0.13.0, 0.13.1 |
| Notificaciones, Dock y barra de menús | 0.13.2 a 0.13.4 |
| Abrir al iniciar sesión en el Mac | 0.13.10 |
| Memoria interna al estilo de Etch | 0.13.6 a 0.13.9 |
| Rendimiento, paquete universal (Apple silicon e Intel) y firma | 0.14.0, 0.14.3, 0.14.5, 0.14.6 |
| Actualización automática | 0.14.7 |
| Workspaces | 1.1 |
| Bots, llamados con `@`, también por workspace | 1.2, 1.3.0 a 1.3.2 |
| Tareas programadas | 1.3.3 a 1.3.8 |
| Skills, MCP y plugins: buscar, instalar, compartir | 1.4 |
| Crear skills y agregar servidores MCP a mano | 1.4.10, 1.4.11 |
| Personalizar atajos | 1.4.12 |
| Perfil, año en cuadros y editor | 1.5 |
| Segunda opinión con `@`, vista general, importar chats | 1.6.0, 1.6 |
| Evolución de la memoria (Etch) | 1.7 |
| Más agentes, actualizaciones en caliente, Linux y Windows | 1.8 |
| iPhone, remoto, SSH, disparadores, computer use | 1.9 |

## Apéndice — Lista completa de releases

La misma lista está en [releases.md](releases.md). Total: **208 releases**.

## Hasta 1.0.0

### Serie 0.4 — Etiquetar el estado actual
- **0.4.0** — Tag `v0.4.0` del estado actual

### Serie 0.5 — Rediseño: base visual, ventana, sidebar y conversación
- **0.5.0** — Preparar el plan y la línea base
- **0.5.1** — Tokens del rediseño
- **0.5.2** — Ventana y material
- **0.5.3** — Controles y estados comunes
- **0.5.4** — Sidebar rediseñada
- **0.5.5** — Cabecera de la conversación
- **0.5.6** — Turno rediseñado: la respuesta primero
- **0.5.7** — Filas de herramientas y razonamiento
- **0.5.8** — Formato de las respuestas
- **0.5.9** — Revisión de la serie

### Serie 0.6 — Rediseño: composer, tarjetas, estados de ventana y sistema
- **0.6.0** — Composer flotante
- **0.6.1** — Menú de modelo y esfuerzo
- **0.6.2** — Anillo de contexto
- **0.6.3** — Cola como píldora
- **0.6.4** — Tarjetas de permisos, preguntas y rewind
- **0.6.5** — Desconexión, errores y cola de avisos
- **0.6.6** — Ventanas angostas, carga y vacíos
- **0.6.7** — Teclado y atajos al estilo macOS
- **0.6.8** — Ícono de la app y marca
- **0.6.9** — Cierre del rediseño de lo existente

### Serie 0.7 — Varios proveedores por sesión y Claude Code
- **0.7.0** — Registro de proveedores en el core
- **0.7.1** — Protocolo y cliente
- **0.7.2** — Daemon con todos los proveedores
- **0.7.3** — Menú de modelos por proveedor
- **0.7.4** — Contrato de Claude Code
- **0.7.5** — Adaptador de Claude Code: turno básico
- **0.7.6** — Claude Code: permisos, preguntas y adjuntos
- **0.7.7** — Claude Code: modelo, esfuerzo y modos
- **0.7.8** — Claude Code: continuidad y rewind
- **0.7.9** — Prueba con tres proveedores

### Serie 0.8 — Antigravity, Muse Code y primer inicio
- **0.8.0** — Crate ACP compartido
- **0.8.1** — Antigravity: turno básico
- **0.8.2** — Antigravity: resto del Driver
- **0.8.3** — Muse Code: turno básico
- **0.8.4** — Muse Code: resto del Driver
- **0.8.5** — Detección de agentes
- **0.8.6** — Conectar un agente
- **0.8.7** — Primer inicio y nueva tarea
- **0.8.8** — Estructura de Ajustes
- **0.8.9** — Pruebas reales con cinco agentes

### Serie 0.9 — Chats, adjuntos, cola, búsqueda y comandos
- **0.9.0** — Editor del composer
- **0.9.1** — Gestión de chats
- **0.9.2** — Archivar y borrar chats
- **0.9.3** — Adjuntos por bytes
- **0.9.4** — Arrastrar, pegar y ver adjuntos
- **0.9.5** — Cola editable
- **0.9.6** — Redirigir sin cancelar
- **0.9.7** — Búsqueda
- **0.9.8** — Tareas del agente y duraciones
- **0.9.9** — Menús `/` y `@`

### Serie 0.10 — Cambios, panel lateral, worktrees y terminal
- **0.10.0** — Diffs en Git
- **0.10.1** — Tarjeta de archivos cambiados y panel de cambios
- **0.10.2** — Panel de archivos
- **0.10.3** — Worktrees en Git y core
- **0.10.4** — Sesión en un worktree
- **0.10.5** — Avisos de conflicto
- **0.10.6** — Preparar worktrees por proyecto
- **0.10.7** — Limpieza de worktrees
- **0.10.8** — Terminal en el daemon
- **0.10.9** — Panel de terminal

### Serie 0.11 — MCP local y orquestación de solo lectura
- **0.11.0** — Servidores MCP por sesión en el Driver
- **0.11.1** — MCP en Codex y Claude Code
- **0.11.2** — Servidor MCP local
- **0.11.3** — Sesiones hijas
- **0.11.4** — Rol Explore
- **0.11.5** — Aprobación y límites
- **0.11.6** — Píldora de agentes
- **0.11.7** — Preguntas de los hijos
- **0.11.8** — Detener y fallos
- **0.11.9** — Roles en Ajustes y prueba real

### Serie 0.12 — Orquestación con edición, plan compartido, límites y continuidad
- **0.12.0** — Rol Build
- **0.12.1** — Rol Review y devoluciones
- **0.12.2** — Prueba conjunta
- **0.12.3** — Datos del core
- **0.12.4** — Tarjeta de propuesta
- **0.12.5** — Integrar y deshacer
- **0.12.6** — Carpeta cambiada y «Ahora no»
- **0.12.7** — Plan compartido
- **0.12.8** — Límites y errores
- **0.12.9** — Esperas y contexto lleno

### Serie 0.13 — Continuidad, sistema, memoria y cierre técnico
- **0.13.0** — Daemon activo con la ventana cerrada
- **0.13.1** — Turnos interrumpidos
- **0.13.2** — Notificaciones y Dock
- **0.13.3** — Ícono de la barra de menús
- **0.13.4** — Lista de la barra de menús
- **0.13.5** — Ajustes restantes de la 1.0
- **0.13.6** — Memoria interna al estilo de Etch
- **0.13.7** — Captura desde el daemon
- **0.13.8** — Índice al iniciar y herramientas de memoria
- **0.13.9** — Cuidado de la memoria y extensiones locales
- **0.13.10** — Abrir al iniciar sesión

### Serie 0.14 — Cierre de la 1.0.0
- **0.14.0** — Rendimiento
- **0.14.1** — Limpieza de datos
- **0.14.2** — Revisión visual completa
- **0.14.3** — Pruebas reales
- **0.14.4** — Seguridad
- **0.14.5** — Paquete universal de macOS
- **0.14.6** — Aviso de versiones nuevas
- **0.14.7** — Actualización automática
- **0.14.8** — Lista E2E ampliada
- **0.14.9** — Uso real
- **0.14.10** — Documentación final

- **1.0.0** — Publicar

## De 1.1 a 2.0.0

### Serie 1.1 — Workspaces
- **1.1.0** — Datos de workspaces
- **1.1.1** — Carpetas en la sidebar
- **1.1.2** — Crear, editar y borrar
- **1.1.3** — Mover proyectos
- **1.1.4** — Cambiar de workspace
- **1.1.5** — Más de cuatro
- **1.1.6** — Alcance de la búsqueda y avisos
- **1.1.7** — Barra de menús por workspace
- **1.1.8** — Plan compartido y memoria por workspace
- **1.1.9** — Revisión de workspaces

### Serie 1.2 — Base de los bots
- **1.2.0** — Vista de solo lectura
- **1.2.1** — Entidad bot
- **1.2.2** — Chief
- **1.2.3** — Bots en la sidebar
- **1.2.4** — Chat con un bot
- **1.2.5** — Crear y editar bots
- **1.2.6** — Bots por `@`
- **1.2.7** — Disparadores y límites
- **1.2.8** — Borrar y recuperar
- **1.2.9** — Ajustes de bots

### Serie 1.3 — Bots por workspace y trabajo en segundo plano
- **1.3.0** — Bots limitados a un workspace
- **1.3.1** — Qué bots leen un chat
- **1.3.2** — Texto no confiable
- **1.3.3** — Programador en el core
- **1.3.4** — Bots programados
- **1.3.5** — Tareas programadas
- **1.3.6** — Horarios en lenguaje natural
- **1.3.7** — Despertar el Mac
- **1.3.8** — Historial de ejecuciones
- **1.3.9** — Revisión

### Serie 1.4 — Skills, servidores MCP y plugins
- **1.4.0** — Skills encontradas
- **1.4.1** — Skills por proyecto y por agente
- **1.4.2** — Compartir skills
- **1.4.3** — Buscar e instalar skills
- **1.4.4** — Servidores MCP existentes
- **1.4.5** — MCP de Círculo para todos
- **1.4.6** — OAuth de MCP
- **1.4.7** — Buscar servidores MCP
- **1.4.8** — Plugins
- **1.4.9** — `/` completo
- **1.4.10** — Crear skills a mano
- **1.4.11** — Agregar servidores MCP a mano
- **1.4.12** — Personalizar atajos

### Serie 1.5 — Perfil y estadísticas
- **1.5.0** — Totales por día
- **1.5.1** — Pie de la sidebar
- **1.5.2** — Pantalla de perfil
- **1.5.3** — El año en cuadros
- **1.5.4** — Totales, proyectos y modelos
- **1.5.5** — Editor de perfil
- **1.5.6** — Copiar como imagen
- **1.5.7** — Nombre para agentes y bots
- **1.5.8** — Uso del plan
- **1.5.9** — Revisión del perfil

### Serie 1.6 — Sesiones: segunda opinión, vista general e importación
- **1.6.0** — Segunda opinión
- **1.6.1** — Preguntas al margen
- **1.6.2** — Posponer y archivar terminados
- **1.6.3** — Dividir la ventana
- **1.6.4** — Vista general de sesiones
- **1.6.5** — Importar conversaciones de los CLIs
- **1.6.6** — Importar desde Zeron u otras apps
- **1.6.7** — Historial de sesiones
- **1.6.8** — Comentarios en líneas del diff
- **1.6.9** — Revisión

### Serie 1.7 — Evolución de la memoria (Etch)
- **1.7.0** — Reglas de destilado más finas
- **1.7.1** — Decisiones enlazadas
- **1.7.2** — Búsqueda por significado
- **1.7.3** — Panel de memoria
- **1.7.4** — Memoria por workspace
- **1.7.5** — Memoria de subagentes y bots
- **1.7.6** — Exportar e importar memoria
- **1.7.7** — Retención y diarios
- **1.7.8** — Revisión opcional de sesiones
- **1.7.9** — Medición y revisión

### Serie 1.8 — Más agentes, terminales y actualizaciones
- **1.8.0** — Perfil ACP genérico
- **1.8.1** — Más agentes
- **1.8.2** — Agentes en la terminal
- **1.8.3** — Actualizaciones en caliente
- **1.8.4** — Linux
- **1.8.5** — Windows
- **1.8.6** — Atajos por plataforma
- **1.8.7** — Matemáticas en línea
- **1.8.8** — Roles personalizados y nietos
- **1.8.9** — Revisión

### Serie 1.9 — Remoto, iPhone y computer use
- **1.9.0** — Contrato de adjuntos remotos
- **1.9.1** — Túnel y emparejamiento
- **1.9.2** — App de iPhone
- **1.9.3** — Avisos en el iPhone
- **1.9.4** — Servidores por SSH
- **1.9.5** — Mover una sesión
- **1.9.6** — Disparadores externos
- **1.9.7** — Computer use: prueba
- **1.9.8** — Computer use: pasos revisables
- **1.9.9** — Seguridad del remoto

### Serie 1.10 — Cierre de la 2.0.0
- **1.10.0** — Rendimiento
- **1.10.1** — Revisión visual
- **1.10.2** — Accesibilidad
- **1.10.3** — Seguridad y privacidad
- **1.10.4** — Pruebas reales
- **1.10.5** — Paquetes
- **1.10.6** — Migraciones
- **1.10.7** — Uso real
- **1.10.8** — Documentación
- **1.10.9** — Notas de versión

- **2.0.0** — Publicar
