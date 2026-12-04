# Inicio de Sesión (`POST /auth/login`)

Autentica a un usuario utilizando su correo electrónico o nombre de usuario y su contraseña, devolviendo un token público PASETO (`access_token`) con su nombre de usuario y rol. Este endpoint es público.

## Autenticación

* **Requerida:** No.

## Parámetros de Entrada

### Headers

| Header | Valor | Requerido |
| :--- | :--- | :--- |
| `Content-Type` | `application/json` | Sí |

### Cuerpo de la Petición (`LoginReq`)

| Campo | Tipo | Requerido | Descripción |
| :--- | :--- | :--- | :--- |
| `identifier` | `string` | Sí | Correo electrónico o nombre de usuario registrado (se recorta con `trim()`). |
| `password` | `string` | Sí | Contraseña en texto plano del usuario (no puede estar vacía). |

#### Ejemplo de Petición

```http
POST /auth/login HTTP/1.1
Content-Type: application/json

{
  "identifier": "juan_perez",
  "password": "PasswordSegura123!"
}
```

## Respuestas

### `200 OK` — Autenticación exitosa

Devuelve el token PASETO generado para el usuario.

```json
{
  "access_token": "v4.public.eyJzdWIiOiJqdWFuX3BlcmV6Iiwicm9sZSI6IlZpZXdlciJ9..."
}
```

### `400 Bad Request` — Error de validación (`AppError::Validation`)

La contraseña está vacía o no cumple con las reglas de validación.

```json
{
  "message": "password: Password is required"
}
```

### `401 Unauthorized` — Credenciales inválidas (`AppError::Authentication`)

No existe un usuario con el `identifier` indicado o la contraseña no coincide con el hash almacenado (`Argon2Error::PasswordInvalid`).

```json
{
  "message": "Unable to authenticate"
}
```

### `500 Internal Server Error` — Error interno (`AppError::Database` / `AppError::Argon2` / `AppError::Paseto` / `AppError::Internal`)

Fallo en la consulta a PostgreSQL, error interno de Argon2 al verificar la contraseña o error al construir/firmar los claims del token PASETO.

```json
{
  "message": "Internal server error"
}
```