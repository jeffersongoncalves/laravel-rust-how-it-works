use laravel::config::Env;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel_rust_how_it_works::{
    HowItWorksServiceProvider, Locales, Step, StepScopes, Translations,
};

fn app(extra: &[(&str, &str)]) -> Application {
    let mut env = vec![
        ("APP_ENV".to_owned(), "testing".to_owned()),
        ("DB_CONNECTION".to_owned(), "primary".to_owned()),
        ("DATABASE_URL".to_owned(), "sqlite::memory:".to_owned()),
    ];
    env.extend(
        extra
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned())),
    );
    Application::configure()
        .replace_env(Env::from_iter(env))
        .with_providers(|providers| {
            providers.add(HowItWorksServiceProvider);
        })
        .refresh_database()
        .create()
}

async fn step(title: Translations, order: i32, is_active: bool) -> laravel::Result<Step> {
    create!(Step {
        icon: Some("user-plus"),
        title,
        description: Translations::from([("en", "Sign up in seconds.")]),
        order,
        is_active,
    })
    .await
}

#[tokio::test]
async fn stores_and_retrieves_translations_per_locale() {
    app(&[])
        .scope(async || {
            let created = create!(Step {
                icon: None::<String>,
                title: Translations::from([
                    ("en", "Create an account"),
                    ("pt_BR", "Crie uma conta")
                ]),
                description: Translations::from([
                    ("en", "Sign up in seconds."),
                    ("pt_BR", "Cadastre-se em segundos."),
                ]),
                order: 0,
                is_active: true,
            })
            .await?;
            let step = Step::find(created.id).await?.expect("stored");
            assert_eq!(step.title.translate("en"), Some("Create an account"));
            assert_eq!(step.title.translate("pt_BR"), Some("Crie uma conta"));
            assert_eq!(
                step.description.translate("pt_BR"),
                Some("Cadastre-se em segundos.")
            );
            assert_eq!(step.icon, None);
            assert!(step.created_at.is_some());
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn falls_back_to_the_fallback_locale() {
    app(&[("APP_FALLBACK_LOCALE", "en")])
        .scope(async || {
            let created = step(Translations::from([("en", "Create an account")]), 0, true).await?;
            let step = Step::find(created.id).await?.expect("stored");
            assert_eq!(step.title.translate("pt_BR"), Some("Create an account"));
            assert_eq!(step.title.get("pt_BR"), None);
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn scopes_active_steps() {
    app(&[])
        .scope(async || {
            step(Translations::from([("en", "On")]), 0, true).await?;
            step(Translations::from([("en", "Off")]), 0, false).await?;
            assert_eq!(Step::active().count().await?, 1);
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn scopes_steps_ordered_by_the_order_column() {
    app(&[])
        .scope(async || {
            let second = step(Translations::from([("en", "Second")]), 2, true).await?;
            let first = step(Translations::from([("en", "First")]), 1, true).await?;
            step(Translations::from([("en", "Hidden")]), 0, false).await?;
            let ids: Vec<i64> = Step::active().ordered().pluck(Step::id).await?;
            assert_eq!(ids, [first.id, second.id]);
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn registers_the_locales_config() {
    app(&[("APP_AVAILABLE_LOCALES", "en,pt_BR")])
        .scope(async || {
            let locales = Locales::current();
            assert_eq!(locales.available, ["en", "pt_BR"]);
            assert_eq!(locales.fallback, "en");
        })
        .await;
}

#[tokio::test]
async fn registers_the_migration_and_creates_the_table() {
    app(&[])
        .scope(async || Step::query().count().await)
        .await
        .unwrap();
}
