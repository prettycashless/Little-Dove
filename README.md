# Little-Dove

A personal website with a small collection of tools, running on its own little server.

## What's here so far

- A login page with a single account (no sign-up)
- A placeholder home page after signing in
- Server-side sessions with Argon2-hashed credentials and login throttling
- Everything rendered on the server; the page itself is plain HTML and CSS

## Stack

- **Rust + Axum** for the HTTP server, Tokio as the async runtime
- **MiniJinja** templates, hand-written CSS
- **Argon2** password hashing, HttpOnly session cookies

## Running

```sh
cargo run
```

Then open <http://localhost:8080>.

Configuration comes from environment variables:

| Variable              | Default      | Purpose                                |
| --------------------- | ------------ | -------------------------------------- |
| `LD_BIND`             | `0.0.0.0:8080` | Address to listen on                 |
| `LD_MASTER_NAME`      | `dovemelody`  | Login name                            |
| `LD_PASSWORD`         | `dvsboard`    | Login password                        |
| `LD_STATIC_DIR`       | `static`      | Where the CSS and icons live           |
| `LD_SESSION_TTL_HOURS`| `12`          | How long a session lasts              |
| `LD_SECURE_COOKIES`   | `0`           | Set to `1` when served over HTTPS      |

Sessions are kept in memory, so restarting the server signs you out.

## Structure

```
src/
  main.rs        bootstrap: config, state, router, serve
  config.rs      environment configuration
  state.rs       shared application state
  templates.rs   template loading and rendering
  middleware.rs  auth guard for protected pages
  auth/
    credentials.rs  Argon2-hashed name and password
    session.rs      in-memory session store
    rate_limit.rs   login attempt throttling
  routes/
    login.rs        login form, submit, logout
    home.rs         the placeholder page
templates/       HTML templates (MiniJinja)
static/          stylesheet and icon
```
