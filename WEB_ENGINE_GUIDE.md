# Motor Web visible: enviar y devolver una respuesta

## Alcance honesto
El modo Web no es un proveedor de inferencia integrado al servidor. Usa el navegador visible del usuario: URL configurable, preparación local del prompt, selección/confirmación de campo y botón en la extensión, y lectura explícita del texto principal visible. No inicia sesión, no usa APIs internas/privadas, no supera CAPTCHA/controles, no manda a escondidas ni recoge respuestas en background. Google AI Mode puede depender de sesión, país y rollout; abrir `google.com` no garantiza que esa vista esté disponible. Debe abrirse manualmente en Google.

## Flujo
1. En Harness elige `Página web · extensión accesible`, dicta/escribe la petición, define la URL (por ejemplo `https://www.google.com/`) y pulsa `Preparar prompt y abrir URL`.
2. En la pestaña original de Harness pulsa la extensión y `Tomar prompt de Harness`, luego `Abrir URL preparada`.
3. En la pestaña destino inspecciona la página, revisa la captura, elige editor y opcionalmente botón. `Insertar y enviar` es un acto explícito; si no eliges botón deja el prompt y envíalo manualmente.
4. Después de que la página muestre una respuesta, pulsa `Leer texto visible`. Para traerla a Harness, vuelve a su pestaña, abre la extensión y pulsa `Importar respuesta a Harness`.

## Límites y estados
- El selector utiliza controles visibles del DOM y atributos ARIA/label/placeholder. La firma se verifica antes de enviar y se detiene si la página cambió. La captura ayuda a inspeccionar, no es la base única de decisión.
- DOM de un sitio puede cambiar; los controles dentro de iframes/cerrados o con semántica pobre pueden no estar disponibles. No hay garantía universal ni se debe adivinar coordenadas.
- El prompt/respuesta se comparte usando `chrome.storage.local` en el perfil local de la extensión para completar el flujo entre pestañas. Evita enviar información sensible. El dictado del navegador puede utilizar un servicio externo de voz.
- Para modelos con salida más fiable, usa la API oficial configurada en servidor. Google AI Mode en la web es diferente de Gemini API.

## Investigación de arquitectura
El repositorio `IngeneoDev/HrnessMultiagent` clonado en el sandbox estaba vacío al inspeccionarlo (sin fuente de arquitectura útil para reutilizar). Se usa un patrón de prueba transparente: controles semánticos y nombres accesibles primero, revisión explícita, firma y revalidación del control, y salida mediante lectura bajo demanda. Playwright documenta que `getByRole()` prioriza cómo los controles se exponen a usuarios/tecnologías de asistencia; la acción espera unicidad, visibilidad, estabilidad, que reciba eventos y esté habilitada. El prototipo de extensión comprueba visibilidad/estado y firma, pero **no** implementa todos los chequeos de actionability de Playwright, así que conserva confirmación humana y ofrece detenerse.

Referencias: [Playwright locators](https://playwright.dev/docs/locators), [actionability](https://playwright.dev/docs/actionability), [ARIA snapshots](https://playwright.dev/docs/aria-snapshots).
