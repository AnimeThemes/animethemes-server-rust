use std::ffi::OsString;
use std::io::Write;
use std::path::Path;

use laravel::config::database::{Database, Host, Source, SslMode};
use laravel::process::Process;
use laravel::time::ToSpan;
use percent_encoding::percent_decode_str;
use url::Url;

use super::DumpGroup;

pub async fn write(group: &DumpGroup, path: &Path) -> laravel::Result<()> {
    let config = laravel::config();

    let url = connection_url(config.section::<Database>())?;

    let mut credentials = tempfile::NamedTempFile::new()?;

    let password = decode(url.password().unwrap_or_default())?;

    writeln!(credentials, "[client]\npassword=\"{}\"", escape_option(&password))?;

    credentials.flush()?;

    let mut defaults = OsString::from("--defaults-file=");

    defaults.push(credentials.path());

    let mut output = OsString::from("--result-file=");

    output.push(path);

    let mut args = vec![
        "mysqldump".into(),
        defaults,
        "--single-transaction".into(),
        "--quick".into(),
        "--no-tablespaces".into(),
        "--set-gtid-purged=OFF".into(),
        "--column-statistics=0".into(),
        "--hex-blob".into(),
        "--default-character-set=utf8mb4".into(),
        output,
    ];

    let host = url.host_str().unwrap_or("localhost").trim_matches(['[', ']']);
    let port = url.port().unwrap_or(3306);
    let user = decode(url.username())?;
    let database = decode(url.path().trim_start_matches('/'))?;

    args.extend(
        [
            format!("--host={host}"),
            format!("--port={port}"),
            format!("--user={user}"),
        ]
        .map(OsString::from),
    );

    let mut protocol = "tcp";

    for (key, value) in url.query_pairs() {
        match key.as_ref() {
            "socket" => {
                protocol = "socket";
                args.push(format!("--socket={value}").into());
            }
            "ssl-mode" => {
                let mode = match value.parse::<SslMode>()? {
                    SslMode::Disable => "DISABLED",
                    SslMode::Prefer => "PREFERRED",
                    SslMode::Require => "REQUIRED",
                    SslMode::VerifyCa => "VERIFY_CA",
                    SslMode::VerifyFull => "VERIFY_IDENTITY",
                };

                args.push(format!("--ssl-mode={mode}").into());
            }
            "ssl-ca" | "ssl-cert" | "ssl-key" => args.push(format!("--{key}={value}").into()),
            _ => {}
        }
    }

    args.push(format!("--protocol={protocol}").into());
    args.push("--".into());
    args.push(database.into());
    args.extend(group.tables.iter().map(OsString::from));

    if !group.optional_tables.is_empty() {
        let mut transaction = laravel::db::begin().await?;

        let tables = transaction.schema().tables().await?;

        transaction.commit().await?;

        args.extend(
            group
                .optional_tables
                .iter()
                .filter(|&&name| tables.iter().any(|table| table.name == name))
                .map(OsString::from),
        );
    }

    Process::new(args)
        .env("MYSQL_TEST_LOGIN_FILE", credentials.path().with_extension("login"))
        .timeout(2.hours())
        .run()
        .await?
        .ensure_successful()?;

    Ok(())
}

fn connection_url(database: &Database) -> laravel::Result<Url> {
    let connection = database
        .connections
        .get(&database.default)
        .ok_or_else(|| laravel::Error::msg("No default database connection is configured"))?;

    let source = match (&connection.write, &connection.source) {
        (Some(endpoint), _) => match endpoint.hosts.as_slice() {
            [Host::Url(url)] => url,
            _ => return Err(laravel::Error::msg("Database dumps require a single writer URL")),
        },
        (None, Source::Url(url)) => url,
        _ => return Err(laravel::Error::msg("Database dumps require a MySQL connection URL")),
    };

    let url = Url::parse(source).map_err(|_| laravel::Error::msg("Invalid database URL for mysqldump"))?;

    if !matches!(url.scheme(), "mysql" | "mariadb") || url.path().trim_matches('/').is_empty() {
        return Err(laravel::Error::msg("Database dumps require a named MySQL database"));
    }

    Ok(url)
}

fn decode(value: &str) -> laravel::Result<String> {
    percent_decode_str(value)
        .decode_utf8()
        .map(|decoded| decoded.into_owned())
        .map_err(|_| laravel::Error::msg("Invalid UTF-8 in database URL"))
}

fn escape_option(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\t', "\\t")
}
