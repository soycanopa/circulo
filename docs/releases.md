# Círculo — Lista completa de releases (0.4.0 → 2.0.0)

Sale de [implement.md](implement.md) (plan aprobado por Carlos el 28 dic 2026). `v0.4.0` es el estado actual de `main`, que se etiqueta antes del rediseño; el rediseño empieza en la serie 0.5. Total: **208 releases**.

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
