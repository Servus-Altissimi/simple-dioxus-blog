# Notes for agents

- This is a template. Keep it small and easy to take apart, and leave out what one blog
  needs and another does not.
- Three programs share `src/lib.rs`: `server` (API and SSR), `dioxus-blog` (frontend) and
  `dioxus-admin` (dashboard).
- `build.rs` turns `assets/scss` into `assets/css`, which stays out of git.
- The admin server has a default password, so it listens on 127.0.0.1 only.
- `PostPage` puts a post's HTML on the page as it is. Everything else is escaped.

Before you are done:

```sh
cargo test --bin server
cargo build --bin server
```
