# **Weather**

## **Ideas implementadas**
- [x] Creación de cuenta
- [x] Inicio de sesion
- [x] Visualizaación de registros
- [x] Registro de logs 

## **Cosas por implementar **

### Backend

**Para registros**
- [x] Registrar un log con api_key

**Para estaciones**
- [x] Creaciónde nueva estación
- [x] Eliminación de una estación
- [x] Modificación de una estación

**Para dispositivos**
- [x] Creación de un nuevo dispositovo
- [x] Eliminación de un dispositivo
- [x] Modificación de un dispositivo

**Para usuarios**
- [ ] Administración de usuarios `(Usuario admin)`
  * Modificación (Completa)
  * Creación (Completa, con permisos) (Solo esta fué lograda)
  * Eliminación 
- [x] Registro de usuario `(Correo de confirmación de cuenta)`
- [x] Inicio de sesión (`Con correo o username`)
- [x] Eliminación de usuario `(Ingresar contraseña para confirmar)`>
- [x] Modificación de usuario `(Nombre, contraseña y correo)`
- [ ] Recuperación de contraseña `(Este no sé cómo hacerlo)`

**Utilidades**
- [x] Descargar registros en varios formatos (`json, ndjson, csv`)
- [x] Encontrar estacion mas cercana 
- [x] Reporte del clima de una estación
- [x] Ver registros de otros lugares (`Posible`)

---

### Frontend

**Para usuarios**
- [ ] Modulo de administración de usuarios
  * Modificación (Completa)
  * Creación (Con permisos)
  * Eliminación
- [ ] Modulo de registro
- [ ] Modulo de inicio de sesión
- [ ] Modulo de eliminación de usuario
- [ ] Modulo de modificación de usuario
- [ ] Modulo de recuperación de contraseña

**Para usuarios especiales**
- [ ] Modulo de administración de estaciones `(Admins)`
- [ ] Modulo de administración de dispositivos `(Admins y Operators)`
- [ ] Modulo de administración de usuarios avanzada `(Admins y Operators, crear usuario con permisos espciales, modificación y eliminación descartada)`

**Utilidades**
- [ ] Visualización en mapa geografico (Olvidar)
- [ ] Detección automatica de posición geografica (Requerido)
- [ ] Compartir archivo (csv, json o ndjson)
- [ ] Aplicación con tema claro y oscuro (Olvidar)
- [ ] Interfaz en multiples idiomas (Olvidar)

---

### IoT Device

**Para usuarios**
- [x] Conexión automatica
- [ ] Envío de registros automaticos (con api_key)
- [ ] Ejecución de instruccion remota (Pitido, no viable por tiempo)


## **Mejoras de proyecto actual**
- [ ] Logs de server reales con traicing (No viable por tiempo)
