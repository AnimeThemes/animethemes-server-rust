use laravel::config::mail::MailerConfig;
use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;
use laravel::mail::{Email, SentMessage, Transport};
use lettre::address::Envelope;
use lettre::{AsyncSmtpTransport, AsyncTransport, Tokio1Executor};

#[derive(Debug, Clone)]
pub struct SmtpConfig {
    pub host: String,
    pub port: u16,
}

#[derive(Debug)]
pub struct SmtpTransport {
    host: String,
    port: u16,
}

impl Transport for SmtpTransport {
    async fn send(&self, email: &Email) -> laravel::Result<SentMessage> {
        let sender = email.from().email().parse::<lettre::Address>()?;

        let recipients = email
            .to()
            .iter()
            .chain(email.cc())
            .chain(email.bcc())
            .map(|address| address.email().parse::<lettre::Address>())
            .collect::<Result<Vec<_>, _>>()?;

        let envelope = Envelope::new(Some(sender), recipients)?;

        let mime = email.to_mime().await?;

        let mailer = AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(&self.host)
            .port(self.port)
            .build();

        mailer.send_raw(&envelope, &mime).await?;

        Ok(SentMessage::default())
    }
}

pub struct SmtpServiceProvider;

impl ServiceProvider for SmtpServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.set(SmtpConfig {
            host: env.get("MAIL_HOST").unwrap_or_else(|| "127.0.0.1".to_string()),
            port: env.get("MAIL_PORT").unwrap_or(1025),
        });

        config.mail.add_mailer("smtp", MailerConfig::custom("smtp"));
    }

    fn register(&self, app: &mut Registrar) {
        app.mail().extend("smtp", async |app, _mailer| {
            let config = app.config().section::<SmtpConfig>();

            Ok(SmtpTransport {
                host: config.host.clone(),
                port: config.port,
            })
        });
    }
}
