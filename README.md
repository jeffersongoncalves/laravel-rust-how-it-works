![Laravel Rust How It Works](banners/laravel-rust-how-it-works.png)

# Laravel Rust How It Works

[![Release](https://img.shields.io/github/v/release/jeffersongoncalves/laravel-rust-how-it-works?style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-how-it-works/releases)
[![Tests](https://img.shields.io/github/actions/workflow/status/jeffersongoncalves/laravel-rust-how-it-works/tests.yml?branch=main&label=tests&style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-how-it-works/actions/workflows/tests.yml)
[![License](https://img.shields.io/github/license/jeffersongoncalves/laravel-rust-how-it-works?style=flat-square)](LICENSE.md)

"How it works" steps for [Laravel for Rust](https://laravel.com/rust):

- **Steps** in a `how_it_works_steps` table: an optional icon, a title and a description, an `order` and an `is_active` flag.
- **Translatable** title and description, stored as a JSON locale map (`{"en":"..","pt_BR":".."}`), the same format as the PHP package, so a database shared with the PHP app reads the same.
- **Locale fallback**: the requested locale, then `APP_FALLBACK_LOCALE`, then any non-empty translation.
- **Scopes**: `active()` and `ordered()`, chainable.

Rust port of [jeffersongoncalves/laravel-how-it-works](https://github.com/jeffersongoncalves/laravel-how-it-works).

> Laravel for Rust is in beta (0.x). This crate follows it and may break with it until 1.0.

## Installation

```toml
[dependencies]
jeffersongoncalves-laravel-rust-how-it-works = "0.1"
```

```rust
providers.add(laravel_rust_how_it_works::HowItWorksServiceProvider);
```

The provider registers the `how_it_works_steps` migration and the locales config. Run the app's migrations.

| Env | Default | |
|---|---|---|
| `APP_AVAILABLE_LOCALES` | empty | Comma list of the locales you translate into, such as `en,pt_BR` |
| `APP_LOCALE` | `en` | The only locale when `APP_AVAILABLE_LOCALES` is empty |
| `APP_FALLBACK_LOCALE` | `en` | Tried when the requested locale has no text |

## Usage

```rust
use laravel::model::create;
use laravel_rust_how_it_works::{Locales, Step, StepScopes, Translations};

create!(Step {
    icon: Some("user-plus"),
    title: Translations::from([("en", "Create an account"), ("pt_BR", "Crie uma conta")]),
    description: Translations::from([("en", "Sign up in seconds."), ("pt_BR", "Cadastre-se em segundos.")]),
    order: 1,
    is_active: true,
}).await?;

for step in Step::active().ordered().get().await? {
    step.title.translate("pt_BR");   // Some("Crie uma conta"), with fallback
    step.title.get("es");            // None: exact locale only
}

Locales::current().available;        // ["en", "pt_BR"] from APP_AVAILABLE_LOCALES
```

`Translations` also has `set(locale, text)`, `locales()` and `translate_with(locale, fallback)`. `Step::query()` gives the full query builder; `StepScopes` adds `.active()` and `.ordered()` to it.

## Differences from the PHP package

- spatie/laravel-translatable is replaced by the `Translations` type: same JSON storage, `translate(locale)` instead of `getTranslation()`. No automatic "current locale" (Laravel for Rust has no app locale): pass the locale.
- The table name is fixed (`how_it_works_steps`); PHP lets you rename it in config.
- `available_locales` comes from the `APP_AVAILABLE_LOCALES` env (comma list) instead of the `app.available_locales` config array.
- No model factory; create steps with `create!`.

## Testing

```bash
cargo test
```

## License

The MIT License (MIT). See [LICENSE](LICENSE.md).
