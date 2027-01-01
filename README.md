# FAQ Box, an example module for Rustavel CMS

A small, complete module for [Rustavel CMS](https://rustavel.dev): a list of questions with create, edit and delete in the admin. Use it to learn how a module is built and how it is packed as a zip file, or copy it as the start of your own.

It is what the two generators of the CMS write, with nothing hidden, so you can compare it with the module you generate yourself.

**[Download faq-box.zip](../../releases/latest)** · [Your first module](https://kb.rustavel.dev/en/first-module.html) · [Install a module from a zip file](https://kb.rustavel.dev/en/modules.html)

## Install it

You need Rustavel 2.0.0 or newer, running from its **source code**, with Rust on the server. A site set up with the install command runs a compiled program and cannot build a module.

- **In the admin:** open **Modules → Add modules**, drop `faq-box.zip` on the page and press **Install**. The program is compiled with the module while the site keeps running.
- **In the terminal:** `rustavel dev:module:install faq-box.zip`

Afterwards the sidebar has a **Faq Items** entry. To remove the module, switch it off first, then use its **Remove** button. In the terminal: `rustavel dev:module:deactivate faq-box`, then `rustavel dev:module:uninstall faq-box`. Its tables stay in the database.

Try it on a test site first, and back up the database before you install any module on a live one.

## What is inside

The folder [`faq-box/`](faq-box) is exactly what is in the zip file.

| Path | What it does |
|---|---|
| `module.toml` | Slug, name, version, summary, authors, and the versions and modules it needs |
| `src/lib.rs` | The provider: registers views, routes, migrations and texts |
| `src/faq_item_routes.rs` | The admin routes, the permissions and the menu entry |
| `src/models/`, `src/tables/`, `src/forms/` | The model, the list table and the form |
| `src/http/` | The handlers and the validated request |
| `database/migrations/` | Creates the tables of the module |
| `resources/lang/en/` | The texts of the module |

## Make your own

In the source code of Rustavel:

```bash
cargo run -- dev:make:module my-module
cargo run -- dev:module:make:crud my-module faq-item
```

Add the lines the second command prints to `src/lib.rs`, then put your name and summary in `module.toml`.

## Pack it as a zip file

```bash
cd modules
zip -r my-module.zip my-module
```

- `module.toml` is at the top of the zip file, or in the one folder at the top.
- `src/lib.rs` must be there. Links and paths that leave the folder are refused.
- `target`, `node_modules` and `.git` are skipped when the module is installed.
- The upload in the admin takes up to 60 MB.
- `requires.rustavel` keeps the module away from a version of the CMS that is too old for it.

A module is compiled into the application and may do everything the application can. Install only modules whose author you trust.

## License

The code of this example is under the [MIT license](LICENSE), so you can copy it into a module of your own. Rustavel CMS itself is proprietary software and is not part of this repository.
