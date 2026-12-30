use laravel::foundation::ApplicationBuilder;
use laravel::validation::PasswordRule;
use laravel::{Application, inertia};
use laravel_mailgun::MailgunServiceProvider;
use laravel_sortable::SortableServiceProvider;

use crate::auth::user_provider::UserProviderWithRoles;
use crate::config::app::AppConfig;
use crate::config::graphql::GraphqlConfig;
use crate::config::media::MediaConfig;
use crate::http::middleware::{self, HandleInertiaRequests};
use crate::models::auth::{Role, User};
use crate::{providers, routes};

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<UserProviderWithRoles>();
        })
        .with_routing(|routing, config| {
            let app = config.section::<AppConfig>().clone();
            let media = config.section::<MediaConfig>().clone();
            let graphql = config.section::<GraphqlConfig>().clone();

            routing
                .routes(move |route| {
                    routes::streams::routes(route, &media);
                })
                .web(move |route| {
                    routes::graphql::routes(route, &graphql, &app);
                })
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, config| {
            let app = config.section::<AppConfig>();
            let media = config.section::<MediaConfig>();
            let graphql = config.section::<GraphqlConfig>();

            let app_url = url::Url::parse(&config.app.url.to_string()).expect("Invalid APP_URL");

            let hosts = [
                Some(app.docker_service.as_str()),
                app_url.host_str(),
                graphql.domain.as_deref(),
                media.video_domain.as_deref(),
                media.audio_domain.as_deref(),
                media.script_domain.as_deref(),
            ]
            .into_iter()
            .flatten()
            .map(str::to_owned)
            .collect::<Vec<_>>();

            middleware
                .trust_proxies(&app.trusted_proxies)
                .trust_hosts(hosts)
                .web(|web| {
                    web.prepend(middleware::trusted_origin)
                        .append(inertia::middleware(HandleInertiaRequests));
                })
                .append(middleware::require_user_agent);
        })
        .with_services(|app| {
            app.instance(PasswordRule::min(8).max(72).mixed_case().numbers().symbols());
        })
        .with_providers(|providers| {
            providers.add(spatie_permission::service_provider::<User, Role>());
            providers.add(SortableServiceProvider);
            providers.add(MailgunServiceProvider);
            providers.add(providers::SmtpServiceProvider);
        })
}

pub fn create() -> Application {
    configure().create()
}
