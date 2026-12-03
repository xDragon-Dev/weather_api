Requisitos de exposición
---
**El equipo deberá explicar:**
* Qué problema resuelve?
* Quién utilizará el sistema? 
* Qué datos se recopilan? 
* Qué decisiones se tomarán con ellos?
* Que beneficios ofrece
* Cómo podría escalarse en un entorno profesional

Arquitectura
---
- [x] Dispisitivo IoT `(ESP32)`
- [x] Comunicación HTTP o QMTT `(HTTP)`
- [x] Backend API REST `(REST, con axum)`
- [x] Base de datos `(Postgresql)`
- [ ] Aplicación Android `(No implementada correctamente todavía)`
- [ ] Seguridad `(No implementado correctamente todavía)`

Requerimientos
---
- [x] El sistema permitirá registrar usuarios e iniciar sesión.
- [ ] Permitirá registrar, consultar y administrar dispositivos IoT. `(Falta consultar y administrar, osea editar)`
- [x] Recibirá datos de al menos un sensor físico o variable simulada.
- [x] Almacenará mediciones en una base de datos.
- [x] Permitirá consultar mediciones actuales e históricas.
- [ ] Presentará datos mediante gráficas, indicadores o estadísticas `(Nunca he mostrado graficas en interfaz web)`.
- [ ] Permitirá configurar al menos un límite o parámetro de operación `(Ni siquiera entiendo qué es esto)`.
- [ ] Generará una alerta cuando se cumpla una condición definida `(Cuando la temperatura, humedad o calidad de aire sean peligrosas mandar una alerta)`
- [ ] Permitirá ejecutar al menos una acción de control sobre el dispositivo o simulador `(Solo que sea un pitido)`
- [ ] Mostrará el estado de conexión o disponibilidad del dispositivo `(Tal vez mostrar ultima conexión)`