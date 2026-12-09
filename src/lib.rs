//! "How it works" steps for Laravel for Rust: an icon, a translatable title and description,
//! an order and an active flag, with `active`/`ordered` scopes and locale fallback.

use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::db::Builder;
use laravel::foundation::ServiceProvider;
use laravel::model::model;
use laravel::time::Timestamp;

mod translations;

pub use translations::{Locales, Translations};

/// One step of a "how it works" section.
#[model(table = "how_it_works_steps")]
pub struct Step {
    pub id: i64,
    /// Icon name or class, free text.
    pub icon: Option<String>,
    pub title: Translations,
    pub description: Translations,
    pub order: i32,
    pub is_active: bool,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// The `active` and `ordered` scopes, chainable on any step query.
pub trait StepScopes {
    /// Only active steps.
    #[must_use]
    fn active(self) -> Self;
    /// By the `order` column, ascending.
    #[must_use]
    fn ordered(self) -> Self;
}

impl StepScopes for Builder<Step> {
    fn active(self) -> Self {
        self.filter(Step::is_active.eq(true))
    }

    fn ordered(self) -> Self {
        self.order_by(Step::order.asc())
    }
}

impl Step {
    /// `Step::query().active()`.
    pub fn active() -> Builder<Self> {
        Self::query().active()
    }

    /// `Step::query().ordered()`.
    pub fn ordered() -> Builder<Self> {
        Self::query().ordered()
    }
}

/// Registers the [`Locales`] config and the steps migration.
pub struct HowItWorksServiceProvider;

impl ServiceProvider for HowItWorksServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.set(Locales::from_env(env));
    }

    fn register(&self, app: &mut Registrar) {
        app.migrations().add(migrations());
    }
}

laravel::db::migrations!(fn migrations = "database/migrations");
