# Registro de Usuario (`POST /auth/register`)

Registra una nueva cuenta de usuario en el sistema asignándole automáticamente el rol de `Viewer`. Este endpoint es público y no requiere autenticación previa.

## Autenticación

* **Requerida:** No.

## Parámetros de Entrada

### Headers

| Header | Valor | Requerido |
| :--- | :--- | :--- |
| `Content-Type` | `application/json` | Sí |

### Cuerpo de la Petición (`RegisterReq`)

| Campo | Tipo | Requerido | Descripción |
| :--- | :--- | :--- | :--- |
| `name` | `string` | Sí | Nombre de usuario único dentro del sistema. |
| `email` | `string` | Sí | Dirección de correo electrónico única y con formato válido. |
| `password` | `string` | Sí | Contraseña en texto plano que será almacenada mediante hash criptográfico (Argon2). |

#### Ejemplo de Petición

```http
POST /auth/register HTTP/1.1
Content-Type: application/json

{
  "name": "juan_perez",
  "email": "juan@ejemplo.com",
  "password": "PasswordSegura123!"
}
```

## Respuestas

### `201 Created` — Usuario registrado exitosamente

La cuenta fue creada en la base de datos. Esta respuesta no devuelve cuerpo.

```http
HTTP/1.1 201 Created
```

### `400 Bad Request` — Error de validación (`AppError::Validation`)

Alguno de los campos (`name`, `email` o `password`) no cumple con las reglas de validación.

```json
{
  "message": "email: Invalid email"
}
```

### `409 Conflict` — Usuario o correo duplicado (`AppError::UserAlreadyExists` / `AppError::EmailAlreadyInUse`)

El nombre de usuario (`users_name_key`) o el correo electrónico (`users_email_key`) ya se encuentran registrados.

```json
{
  "message": "User already exists"
}
```
o
```json
{
  "message": "Email is already in use"
}
```

### `500 Internal Server Error` — Error interno (`AppError::Argon2` / `AppError::Database` / `AppError::Internal`)

Fallo inesperado al calcular el hash de la contraseña o al ejecutar la inserción en PostgreSQL.

```json
{
  "message": "Internal server error"
}
```