# Dioxus Blog

## THIS IS NOT PRODUCTION READY, THIS CODE IS MEANT TO BE USED AS AN TEMPLATE! SECURITY IS MINIMAL!

A very simple, full-stack blog template built with Rust and Dioxus (and love). Features server-side rendering, an admin dashboard, and sql-storage.

## Features

- **SSR-enabled Public Blog**
- **Admin Dashboard**
- **Rich Editor**
- **Authentication**
- **Image Uploads**

## Depencies
- ```cargo```
- ```dioxus-cli```

## Default Creds
```
Username: admin
Password: admin123
```

**Change these how you see fit**

## Project Structure
```
src/
├── client/     # Blog frontend
├── server/     # API and SSR
├── admin/      # Admin dashboard
└── lib.rs      # Shared types 
```

## Database

Uses sqlx (`blog.db`) for storage. Created automatically on first run.

## Building 
```bash
# Build client and run server
dx build --bin dioxus-blog --release
cargo run --bin server 

# Host admin dashboard
dx serve --bin dioxus-admin --port 6603 &
```

