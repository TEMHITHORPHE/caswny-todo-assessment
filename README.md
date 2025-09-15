# 📝 Caswny Todo Assess API

Welcome to the Caswny Todo Assess API! 🚀

A stylish, modern RESTful API built with Rust, Axum, and SQLx, designed for managing todos with user authentication. Powered by SQLite for easy local development.

## 📦 Features
- User registration & login with JWT authentication
- CRUD operations for todos
- Secure endpoints (protected with JWT)
- Health check endpoint

---

## 🌐 API Endpoints

### Public Endpoints

#### 1. `GET /healthcheck`
- **Description:** Check if the API is running
- **Response:**
  ```json
  {
    "msg": "Running Axum & SQLite like a pro",
    "status": "OK"
  }
  ```

#### 2. `POST /register`
- **Description:** Register a new user
- **Body:**
  ```json
  {
    "username": "string",
    "password": "string"
  }
  ```
- **Response:**
  ```json
  {
    "msg": "User created succesfully",
    "user_id": 1,
    "token": "<JWT>"
  }
  ```

#### 3. `POST /login`
- **Description:** Login and receive JWT token
- **Body:**
  ```json
  {
    "username": "string",
    "password": "string"
  }
  ```
- **Response:**
  ```json
  {
    "msg": "Credentials valid",
    "user_id": 1,
    "token": "<JWT>"
  }
  ```

---

### Protected Endpoints (require JWT in `Authorization: Bearer <token>` header)

#### 4. `GET /api/v1/todo`
- **Description:** Get all todos for the authenticated user
- **Response:**
  ```json
  [
    {
      "id": 1,
      "user_id": 1,
      "title": "Buy milk",
      "done": false,
      "created_at": "2025-09-15T12:00:00Z"
    },
    ...
  ]
  ```

#### 5. `POST /api/v1/todo`
- **Description:** Create a new todo
- **Body:**
  ```json
  {
    "text": "Buy milk",
    "done": false
  }
  ```
- **Response:**
  ```json
  {
    "msg": "Todo created",
    "todo": {
      "id": 2,
      "user_id": 1,
      "title": "Buy milk",
      "done": false,
      "created_at": "2025-09-15T12:01:00Z"
    }
  }
  ```

#### 6. `GET /api/v1/todo/{todo_id}`
- **Description:** Get a specific todo by ID
- **Response:**
  ```json
  {
    "id": 2,
    "user_id": 1,
    "title": "Buy milk",
    "done": false,
    "created_at": "2025-09-15T12:01:00Z"
  }
  ```

#### 7. `PATCH /api/v1/todo/{todo_id}`
- **Description:** Update a todo
- **Body:**
  ```json
  {
    "text": "Buy bread",
    "done": true
  }
  ```
- **Response:**
  ```json
  {
    "id": 2,
    "user_id": 1,
    "title": "Buy bread",
    "done": true,
    "created_at": "2025-09-15T12:01:00Z"
  }
  ```

#### 8. `DELETE /api/v1/todo/{todo_id}`
- **Description:** Delete a todo
- **Response:**
  ```json
  {
    "msg": "Todo deleted"
  }
  ```

---

## 🗃️ Database Setup (SQLX + SQLite)

1. **Install SQLX CLI:**
   ```sh
   cargo install sqlx-cli --no-default-features --features sqlite
   ```
2. **Configure `.env`:**
   Ensure your `.env` file contains:
   ```env
   DATABASE_URL=sqlite://./data/todo.db
   SIGNING_KEY=your-signing-key
   VERIFYING_KEY=your-verifying-key
   ```
3. **Run Migration:**
   ```sh
   sqlx migrate run
   ```
   This will create the necessary tables (`users`, `todos`) as defined in `migrations/20250912025642_setup-schema.sql`.

---

## 🛡️ Authentication
- All `/api/v1/todo` endpoints require a valid JWT token in the `Authorization` header.
- Tokens are returned on registration and login.

---

## 🧑‍💻 Tech Stack
- Rust 🦀
- Axum
- SQLx
- SQLite

---

## 💡 Tips
- Use [Bruno](https://www.usebruno.com/) or [Postman](https://www.postman.com/) for API testing (see `caswny-assess-api-collection/` for ready-to-use requests).
- For development, use the provided `.env` and migration files.

---

## ✨ Enjoy building with Caswny Todo Assess! ✨
