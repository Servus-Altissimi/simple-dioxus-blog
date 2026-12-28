# Dioxus Blog

## THIS IS NOT PRODUCTION READY, THIS CODE IS MEANT TO BE USED AS A TEMPLATE! SECURITY IS MINIMAL!

A very simple, full-stack blog template built with Rust and Dioxus (and love). Features server-side rendering, an admin dashboard, and sql-storage.

## Features

- **SSR-enabled Public Blog**
- **Admin Dashboard**
- **Rich Editor**
- **Authentication**
- **Image Uploads**

## Dependencies
- `cargo`
- `dioxus-cli` 0.7

## Default Creds
```
Username: admin
Password: admin123
```

**Change these in `src/lib.rs` before the first start.** After that the login is in `blog.db`.

The admin server only listens on your own computer, on port 6602. The blog itself is on port 8080, for everyone who can reach it.

## Project Structure
```
src/
  client/   Blog frontend
  server/   API and SSR
  admin/    Admin dashboard
  lib.rs    Shared types
```

## Database

Uses SQLite through sqlx. `blog.db` is made on the first start.

## Building
```bash
# Build client and run server
dx build --bin dioxus-blog --release
cargo run --bin server

# Host admin dashboard
dx serve --bin dioxus-admin --port 6603
```

The server renders whole pages by itself. The client build is not hooked up to them yet: the page asks for `/assets/dioxus/dioxus-blog.js`, which nothing puts there.
