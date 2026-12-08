# Harness multiagente — aplicación de escritorio local (prototipo)

## Aplicación de escritorio (prioridad)
El punto de entrada de escritorio es `desktop_app.py` (Tkinter, Python estándar): muestra estado del servidor Qwen local, consola con actividad, memorias SQLite compartidas/por rol y navegador visible del sistema. Ejecuta `python desktop_app.py` (Windows: `py desktop_app.py`) o usa `run-desktop.sh` en Linux/macOS. El botón de prueba REA abre `https://github.com/morluto/rea` en el navegador predeterminado, obtiene el README público y lo pasa a Qwen local; el log diferencia apertura del navegador, lectura HTTP y respuesta del modelo. No introduce texto ni pulsa botones de GitHub.

Qwen se administra desde la app. **Descargar Qwen** trae el GGUF (~484 MB) y valida SHA-256. El binario llama.cpp se obtiene desde el botón/enlace oficial y se selecciona con **Elegir…** en llama-server. Luego **Iniciar modelo local** carga el modelo y expone solo loopback `127.0.0.1:11435`; el estado y el log de carga se ven en la ventana. También puede usarse un servidor OpenAI-compatible local ya iniciado con la URL editable `LOCAL_LLM_BASE_URL` (por defecto `http://127.0.0.1:11435/v1`). La prueba local consume tiempo en CPU. La base local queda en `~/.local/share/harness-multiagente/student_memory.sqlite3` (o `XDG_DATA_HOME`) en Linux/macOS, o `%LOCALAPPDATA%\\harness-multiagente\\student_memory.sqlite3` en Windows.

Requisitos para correr desde fuente: Python 3.10+ y Tkinter (en Linux, instala el paquete `python3-tk` de tu distribución). Windows: instala Python oficial con Tcl/Tk habilitado; ejecuta `py desktop_app.py`. Linux: `python3 desktop_app.py`. Los scripts Python no necesitan `pip install` para iniciar la app. El navegador predeterminado (Chrome/Firefox) se abre de forma visible por petición desde la ventana. La lectura del README es una petición HTTP independiente, queda anotada en actividad y se aporta como contexto a Qwen; no se simula que Qwen haya hecho clic en GitHub.

**Límite del entorno de desarrollo:** el preview remoto no puede abrir una ventana gráfica en el computador del usuario. La app desktop se ejecuta en la máquina donde se inicia; este sandbox no tiene Chrome/Firefox instalado ni un display. La interfaz web debajo es solo un prototipo auxiliar y no sustituye la app de escritorio.

### Publicar después de verificar
Primero validar la app en un computador con Python + Tkinter y un servidor local Qwen; después crear commit y publicar. No se ha hecho push a GitHub.

## Envío accesible a Gemini.com sin copiar/pegar (Chrome/Edge)
Hay una extensión MV3 en `accessibility-extension/` para una prueba visible de accesibilidad: abre una pestaña normal de `gemini.google.com`, pulsa el icono de la extensión, dicta o escribe el prompt y pulsa **Enviar al tab activo**. Intenta introducirlo en el editor y pulsar Enviar; si no reconoce el botón, deja el texto en el editor para que se pulse manualmente. No inicia sesión, no lee ni extrae respuestas, no usa sesiones ocultas, perfiles rotativos ni proxies. Los cambios del DOM de Gemini pueden romper el selector; en ese caso informa que no pudo enviar.

Para cargarla en Chrome/Edge: abre `chrome://extensions` (Edge: `edge://extensions`), activa **Modo de desarrollador**, elige **Cargar descomprimida** y selecciona la carpeta `accessibility-extension`. Requiere que el usuario ya haya iniciado sesión normalmente en la página oficial. La extensión solo actúa tras una pulsación explícita del usuario en la pestaña activa. Dictado usa SpeechRecognition del navegador; puede enviar audio a un servicio de reconocimiento según navegador/configuración.

Prueba funcional local del script: `node --check accessibility-extension/popup.js`. La inyección final debe verificarse en el navegador del usuario con su propia sesión; el sandbox no tiene esa sesión ni puede probar la UI real de Gemini.

## Vista web de prueba
Desde la carpeta del proyecto ejecuta `python3 demo_server.py` (Linux) o `py demo_server.py` (Windows), y abre `http://localhost:8000`. Sin clave funciona en modo DEMO e indica explícitamente que no invoca ningún modelo.

Para habilitar Gemini API localmente, configura `GEMINI_API_KEY` en el entorno del proceso servidor antes de iniciarlo. En PowerShell: `$env:GEMINI_API_KEY='TU_CLAVE'; py demo_server.py`. En Linux: `GEMINI_API_KEY='TU_CLAVE' python3 demo_server.py`. No pongas esa clave en el HTML, en el ZIP ni en Git. El endpoint envía las solicitudes a la API oficial de Gemini; no automatiza gemini.com.

MVP local para Windows y Linux: Rust CLI, registro SQLite local (WAL), backends para **Gemini API oficial** y **Amazon Ergo-1.0 en Amazon Bedrock** (Chat Completions), captura de uso reportado si el proveedor lo devuelve y registro de errores. No crea/rota cuentas ni elude cuotas. Aún no implementa multiagentes ni UI Tauri; el preview web está en `demo_server.py`.

## Requisitos
- Rust stable + Cargo.
- Una API key propia de Google AI Studio / Gemini API. El nivel gratuito, los modelos disponibles y las cuotas dependen del proyecto y pueden cambiar. Revisa tu cuota en AI Studio; nunca pongas la clave en Git.

## Ejecutar
```sh
cargo test
cargo run -- doctor
```
Configura `GEMINI_API_KEY` como variable de entorno (no como argumento):

Linux/macOS:
```sh
export GEMINI_API_KEY='TU_CLAVE'
cargo run -- ask "Responde en español: prueba de conexión"
```
Windows PowerShell:
```powershell
$env:GEMINI_API_KEY = 'TU_CLAVE'
cargo run -- ask "Responde en español: prueba de conexión"
```
Opcional: `GEMINI_MODEL` cambia el id del modelo. Por defecto `gemini-4-hydrogen` según la página de modelos consultada; selecciona en AI Studio el modelo accesible por tu proyecto y ajusta la variable si corresponde.

## Amazon Ergo en Bedrock (remoto; no CPU local)
El backend Rust `--provider ergo` usa la API Chat Completions documentada de Amazon Bedrock. Requiere acceso Bedrock habilitado y una Bedrock API key configurada en `AWS_BEARER_TOKEN_BEDROCK`; `AWS_REGION` por defecto es `us-west-2` y el perfil `global.amazon.ergo-1.0`. Ejemplo:

Linux: `AWS_BEARER_TOKEN_BEDROCK='TU_TOKEN' cargo run -- ask --provider ergo "Resume este objetivo en una frase"`
PowerShell: `$env:AWS_BEARER_TOKEN_BEDROCK='TU_TOKEN'; cargo run -- ask --provider ergo "Resume este objetivo en una frase"`

El servicio es de pago según uso y las llamadas reales requieren credenciales, acceso de cuenta, región/perfil disponible y permisos. No hay una prueba en vivo sin tus credenciales. Amazon Ergo es un modelo MoE de 1,1 billones de parámetros (55 mil millones activos por token); el checkpoint MXFP4 descargable es de aproximadamente 626 GB. Así que “Amazon tiene instancias con CPU” no significa que Ergo sea un modelo CPU pequeño para una PC común: el backend añadido es **remoto por Bedrock**, no ejecución local en CPU. [Ficha de Amazon Bedrock](https://docs.aws.amazon.com/bedrock/latest/userguide/model-card-amazon-ergo-1-0.html) · [Pesos del modelo](https://huggingface.co/Amazon-FMR/Ergo).

La base se almacena en `%LOCALAPPDATA%\\harness-multiagente\\events.sqlite3` en Windows y `$XDG_DATA_HOME/harness-multiagente/events.sqlite3` (o `~/.local/share/...`) en Linux. Esto es prototipo, sin cifrado de DB todavía: no uses prompts sensibles. `cargo run -- history` lista ejecuciones recientes.

## Pruebas y límites
Validación realizada en este entorno: `cargo test --locked` pasó 3 pruebas unitarias (parseo de respuesta/uso, ausencia de métricas sin reportar, respuesta malformada). La compilación del binario de ejecución local no quedó verificada: el linker del sandbox terminó con error Bus al intentar enlazar `cargo run`; debe verificarse en Windows/Linux mediante CI y localmente. La llamada real requiere una clave y no se hizo en CI. El entorno de construcción puede no tener credenciales. Fallback, planificación multiagente, control de presupuestos, sandbox y backups están pendientes. No hay promesa de cuota o disponibilidad gratuitas.

## Publicación en GitHub
Este entorno no tiene un conector de GitHub disponible. Cuando el usuario cree un repo vacío público, se puede conectar mediante Git remoto desde su computadora; antes de publicar, revisar historial para asegurar que no haya secretos.

## Referencias de implementación
- Gemini API `generateContent`: https://ai.google.dev/api/generate-content
- Modelos disponibles (verifica el nombre/model access en AI Studio): https://ai.google.dev/gemini-api/docs/models
- Límites por proyecto y tiers: https://ai.google.dev/gemini-api/docs/rate-limits
