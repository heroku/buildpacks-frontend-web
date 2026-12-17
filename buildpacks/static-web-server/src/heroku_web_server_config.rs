use serde::de::{MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use std::collections::BTreeMap;
use std::fmt::Formatter;
use std::path::PathBuf;

pub(crate) const DEFAULT_DOC_ROOT: &str = "public";
pub(crate) const DEFAULT_DOC_INDEX: &str = "index.html";

#[derive(Deserialize, Debug, Default, Clone)]
pub(crate) struct HerokuWebServerConfig {
    pub(crate) build: Option<Executable>,
    pub(crate) root: Option<PathBuf>,
    pub(crate) index: Option<String>,
    pub(crate) errors: Option<ErrorsConfig>,
    #[serde(default, deserialize_with = "deserialize_path_matched_headers")]
    pub(crate) headers: Option<Vec<PathMatchedHeader>>,
    #[serde(default, deserialize_with = "deserialize_env_matched_headers")]
    pub(crate) headers_for_env: Option<Vec<EnvMatchedHeader>>,
    pub(crate) runtime_config: Option<RuntimeConfig>,
    pub(crate) precompress: Option<bool>,
    pub(crate) caddy_server_opts: Option<CaddyServerOpts>,
}

#[derive(Deserialize, Eq, PartialEq, Debug, Default, Clone)]
pub(crate) struct ErrorsConfig {
    #[serde(rename = "404")]
    pub(crate) custom_404_page: Option<ErrorConfig>,
}

#[derive(Deserialize, Eq, PartialEq, Debug, Default, Clone)]
pub(crate) struct ErrorConfig {
    pub(crate) file_path: PathBuf,
    pub(crate) status: Option<u16>,
    pub(crate) path_exclusions: Option<Vec<String>>,
}

#[derive(Deserialize, Eq, PartialEq, Debug, Default, Clone)]
pub(crate) struct Executable {
    pub(crate) command: String,
    pub(crate) args: Option<Vec<String>>,
}

#[derive(Deserialize, Eq, PartialEq, Debug, Default, Clone)]
pub(crate) struct PathMatchedHeader {
    pub(crate) path_matcher: String,
    pub(crate) key: String,
    pub(crate) value: String,
}

#[derive(Deserialize, Eq, PartialEq, Debug, Default, Clone)]
pub(crate) struct EnvMatchedHeader {
    pub(crate) env_matcher: String,
    pub(crate) path_matcher: String,
    pub(crate) key: String,
    pub(crate) value: String,
}

#[derive(Deserialize, Eq, PartialEq, Debug, Default, Clone)]
pub(crate) struct RuntimeConfig {
    pub(crate) enabled: Option<bool>,
    pub(crate) html_files: Option<Vec<String>>,
}

#[derive(Deserialize, Eq, PartialEq, Debug, Default, Clone)]
pub(crate) struct CaddyServerOpts {
    pub(crate) templates: Option<bool>,
    pub(crate) access_logs: Option<CaddyAccessLogsConfig>,
    pub(crate) basic_auth: Option<bool>,
    pub(crate) clean_urls: Option<bool>,
    pub(crate) static_responses: Option<Vec<CaddyStaticResponseConfig>>,
}

#[derive(Deserialize, Eq, PartialEq, Debug, Default, Clone)]
pub(crate) struct CaddyAccessLogsConfig {
    pub(crate) enabled: Option<bool>,
    pub(crate) sampling_interval: Option<i64>,
    pub(crate) sampling_first: Option<i64>,
    pub(crate) sampling_thereafter: Option<i64>,
}

#[derive(Deserialize, Eq, PartialEq, Debug, Default, Clone)]
pub(crate) struct CaddyStaticResponseConfig {
    pub(crate) host_matcher: Option<String>,
    pub(crate) path_matcher: Option<String>,
    pub(crate) status: Option<u16>,
    #[serde(default, deserialize_with = "deserialize_headers")]
    pub(crate) headers: Option<Vec<Header>>,
    pub(crate) body: Option<String>,
}

#[derive(Serialize, Deserialize, Eq, PartialEq, Debug, Default, Clone)]
pub(crate) struct Header {
    pub(crate) key: String,
    pub(crate) value: String,
}

fn deserialize_headers<'de, D>(d: D) -> Result<Option<Vec<Header>>, D::Error>
where
    D: Deserializer<'de>,
{
    let deserialized = d.deserialize_map(HeadersVisitor)?;

    if deserialized.is_empty() {
        Ok(None)
    } else {
        Ok(Some(deserialized))
    }
}

struct HeadersVisitor;

impl<'de> Visitor<'de> for HeadersVisitor {
    type Value = Vec<Header>;

    fn expecting(&self, formatter: &mut Formatter) -> std::fmt::Result {
        write!(formatter, "an HTTP header map")
    }

    fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
    where
        A: MapAccess<'de>,
    {
        let mut result = vec![];
        while let Some((key, value)) = map.next_entry::<String, String>()? {
            result.push(Header {
                key: key.clone(),
                value: value.clone(),
            });
        }

        Ok(result)
    }
}

fn deserialize_path_matched_headers<'de, D>(
    d: D,
) -> Result<Option<Vec<PathMatchedHeader>>, D::Error>
where
    D: Deserializer<'de>,
{
    let deserialized = d.deserialize_map(PathMatchedHeadersVisitor)?;

    if deserialized.is_empty() {
        Ok(None)
    } else {
        Ok(Some(deserialized))
    }
}

struct PathMatchedHeadersVisitor;

impl<'de> Visitor<'de> for PathMatchedHeadersVisitor {
    type Value = Vec<PathMatchedHeader>;

    fn expecting(&self, formatter: &mut Formatter) -> std::fmt::Result {
        write!(formatter, "a path-matched HTTP header map")
    }

    fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
    where
        A: MapAccess<'de>,
    {
        let mut result = vec![];
        while let Some((key, value)) = map.next_entry::<String, BTreeMap<String, String>>()? {
            for (header_key, header_value) in value {
                result.push(PathMatchedHeader {
                    path_matcher: key.clone(),
                    key: header_key,
                    value: header_value,
                });
            }
        }

        Ok(result)
    }
}

fn deserialize_env_matched_headers<'de, D>(d: D) -> Result<Option<Vec<EnvMatchedHeader>>, D::Error>
where
    D: Deserializer<'de>,
{
    let deserialized = d.deserialize_map(EnvMatchedHeadersVisitor)?;

    if deserialized.is_empty() {
        Ok(None)
    } else {
        Ok(Some(deserialized))
    }
}

struct EnvMatchedHeadersVisitor;

impl<'de> Visitor<'de> for EnvMatchedHeadersVisitor {
    type Value = Vec<EnvMatchedHeader>;

    fn expecting(&self, formatter: &mut Formatter) -> std::fmt::Result {
        write!(formatter, "an env-matched, path-matched HTTP header map")
    }

    fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
    where
        A: MapAccess<'de>,
    {
        let mut result = vec![];
        while let Some((env_matcher, path_map)) =
            map.next_entry::<String, BTreeMap<String, BTreeMap<String, String>>>()?
        {
            for (path_matcher, headers) in path_map {
                for (header_key, header_value) in headers {
                    result.push(EnvMatchedHeader {
                        env_matcher: env_matcher.clone(),
                        path_matcher: path_matcher.clone(),
                        key: header_key,
                        value: header_value,
                    });
                }
            }
        }

        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use toml::toml;

    #[test]
    fn custom_errors() {
        let toml_config = toml! {
            [errors]
            404.file_path = "error-404.html"
        };

        let parsed_config = toml_config.try_into::<HerokuWebServerConfig>().unwrap();
        assert_eq!(parsed_config.build, None);
        assert_eq!(parsed_config.root, None);
        assert_eq!(parsed_config.index, None);
        assert_eq!(parsed_config.headers, None);
        assert_eq!(
            parsed_config.errors,
            Some(ErrorsConfig {
                custom_404_page: Some(ErrorConfig {
                    file_path: PathBuf::from("error-404.html"),
                    status: None,
                    path_exclusions: None,
                }),
            })
        );
    }

    #[test]
    fn custom_errors_with_path_exclusions() {
        let toml_str = r#"
            [errors]
            404.file_path = "index.html"
            404.status = 200
            404.path_exclusions = ["/assets/*", "/static/*"]
        "#;

        let parsed_config: HerokuWebServerConfig = toml::from_str(toml_str).unwrap();
        assert_eq!(
            parsed_config.errors,
            Some(ErrorsConfig {
                custom_404_page: Some(ErrorConfig {
                    file_path: PathBuf::from("index.html"),
                    status: Some(200),
                    path_exclusions: Some(vec!["/assets/*".to_string(), "/static/*".to_string()]),
                }),
            })
        );
    }

    #[test]
    fn build_command() {
        let toml_config = toml! {
            [build]
            command = "echo"
            args = ["Hello world"]
        };

        let parsed_config = toml_config.try_into::<HerokuWebServerConfig>().unwrap();
        assert_eq!(
            parsed_config.build,
            Some(Executable {
                command: "echo".to_string(),
                args: Some(vec!["Hello world".to_string()]),
            })
        );
        assert_eq!(parsed_config.root, None);
        assert_eq!(parsed_config.index, None);
        assert_eq!(parsed_config.headers, None);
        assert_eq!(parsed_config.errors, None);
    }

    #[test]
    fn custom_runtime_config_disabled() {
        let toml_config = toml! {
            [runtime_config]
            enabled = false
        };

        let parsed_config = toml_config.try_into::<HerokuWebServerConfig>().unwrap();
        assert_eq!(parsed_config.build, None);
        assert_eq!(parsed_config.root, None);
        assert_eq!(parsed_config.runtime_config.unwrap().enabled, Some(false));
        assert_eq!(parsed_config.headers, None);
        assert_eq!(parsed_config.errors, None);
    }

    #[test]
    fn custom_runtime_config_html_files() {
        let toml_config = toml! {
            [runtime_config]
            html_files = ["main.html", "admin.html"]
        };

        let parsed_config = toml_config.try_into::<HerokuWebServerConfig>().unwrap();
        assert_eq!(parsed_config.build, None);
        assert_eq!(parsed_config.root, None);
        assert_eq!(
            parsed_config.runtime_config.unwrap().html_files,
            Some(vec!["main.html".to_string(), "admin.html".to_string()])
        );
        assert_eq!(parsed_config.headers, None);
        assert_eq!(parsed_config.errors, None);
    }

    #[test]
    fn custom_caddy_server_opts() {
        // Use a TOML string here, because the toml! macro forces integers to fit i32
        // instead of deserializing directly into the access_log's numeric type i64.
        let toml_str = r#"
            [caddy_server_opts]
            templates = true
            basic_auth = true
            clean_urls = true

            [caddy_server_opts.access_logs]
            enabled = true
            sampling_interval = 60_000_000_000
            sampling_first = 1000
            sampling_thereafter = 1000

            [[caddy_server_opts.static_responses]]
            host_matcher = "original.example.com"
            status = 301
            [caddy_server_opts.static_responses.headers]
            "Location" = "https://new.example.com{http.request.uri}"
            "X-Redirected-From" = "original.example.com"

            [[caddy_server_opts.static_responses]]
            path_matcher = "/blog/*"
            status = 301
            [caddy_server_opts.static_responses.headers]
            "Location" = "https://new.example.com/new-blog/{http.request.uri.path.file}"
        "#;

        let parsed_config: HerokuWebServerConfig = toml::from_str(toml_str).unwrap();
        assert_eq!(parsed_config.build, None);
        assert_eq!(parsed_config.root, None);
        assert_eq!(parsed_config.runtime_config, None);
        assert_eq!(
            parsed_config.caddy_server_opts.as_ref().unwrap().templates,
            Some(true)
        );
        assert_eq!(
            parsed_config.caddy_server_opts.as_ref().unwrap().basic_auth,
            Some(true)
        );
        assert_eq!(
            parsed_config.caddy_server_opts.as_ref().unwrap().clean_urls,
            Some(true)
        );
        assert_eq!(
            parsed_config
                .caddy_server_opts
                .as_ref()
                .unwrap()
                .access_logs
                .as_ref()
                .unwrap()
                .enabled,
            Some(true)
        );
        assert_eq!(
            parsed_config
                .caddy_server_opts
                .as_ref()
                .unwrap()
                .access_logs
                .as_ref()
                .unwrap()
                .sampling_interval,
            Some(60_000_000_000)
        );
        assert_eq!(
            parsed_config
                .caddy_server_opts
                .as_ref()
                .unwrap()
                .access_logs
                .as_ref()
                .unwrap()
                .sampling_first,
            Some(1000)
        );
        assert_eq!(
            parsed_config
                .caddy_server_opts
                .as_ref()
                .unwrap()
                .access_logs
                .as_ref()
                .unwrap()
                .sampling_thereafter,
            Some(1000)
        );
        assert_eq!(parsed_config.headers, None);
        assert_eq!(parsed_config.errors, None);

        assert_eq!(
            parsed_config
                .caddy_server_opts
                .as_ref()
                .unwrap()
                .static_responses,
            Some(vec![
                CaddyStaticResponseConfig {
                    host_matcher: Some("original.example.com".to_string()),
                    path_matcher: None,
                    status: Some(301),
                    headers: Some(vec![
                        Header {
                            key: "Location".to_string(),
                            value: "https://new.example.com{http.request.uri}".to_string()
                        },
                        Header {
                            key: "X-Redirected-From".to_string(),
                            value: "original.example.com".to_string()
                        }
                    ]),
                    body: None
                },
                CaddyStaticResponseConfig {
                    host_matcher: None,
                    path_matcher: Some("/blog/*".to_string()),
                    status: Some(301),
                    headers: Some(vec![Header {
                        key: "Location".to_string(),
                        value: "https://new.example.com/new-blog/{http.request.uri.path.file}"
                            .to_string()
                    }]),
                    body: None
                }
            ])
        );
    }

    #[test]
    fn custom_root() {
        let toml_config = toml! {
            root = "files/web"
        };

        let parsed_config = toml_config.try_into::<HerokuWebServerConfig>().unwrap();
        assert_eq!(parsed_config.build, None);
        assert_eq!(parsed_config.root, Some(PathBuf::from("files/web")));
        assert_eq!(parsed_config.index, None);
        assert_eq!(parsed_config.headers, None);
        assert_eq!(parsed_config.errors, None);
    }

    #[test]
    fn custom_index() {
        let toml_config = toml! {
            index = "main.html"
        };

        let parsed_config = toml_config.try_into::<HerokuWebServerConfig>().unwrap();
        assert_eq!(parsed_config.build, None);
        assert_eq!(parsed_config.root, None);
        assert_eq!(parsed_config.index, Some("main.html".to_string()));
        assert_eq!(parsed_config.headers, None);
        assert_eq!(parsed_config.errors, None);
    }

    #[test]
    fn custom_headers() {
        let toml_config = toml! {
            [headers]
            "*".X-Global = "Hello"
            "/".X-Only-Default = "Hiii"
            "*.html".X-Only-HTML = "Hi"
            "/images/*".X-Only-Images = "HAI"
        };

        let parsed_config = toml_config.try_into::<HerokuWebServerConfig>().unwrap();
        assert_eq!(parsed_config.build, None);
        assert_eq!(parsed_config.root, None);
        assert_eq!(parsed_config.index, None);
        assert_eq!(parsed_config.errors, None);

        assert_eq!(
            parsed_config.headers,
            Some(vec![
                PathMatchedHeader {
                    path_matcher: String::from("*"),
                    key: String::from("X-Global"),
                    value: String::from("Hello")
                },
                PathMatchedHeader {
                    path_matcher: String::from("/"),
                    key: String::from("X-Only-Default"),
                    value: String::from("Hiii")
                },
                PathMatchedHeader {
                    path_matcher: String::from("*.html"),
                    key: String::from("X-Only-HTML"),
                    value: String::from("Hi")
                },
                PathMatchedHeader {
                    path_matcher: String::from("/images/*"),
                    key: String::from("X-Only-Images"),
                    value: String::from("HAI")
                },
            ])
        );
    }

    #[test]
    fn custom_headers_for_env() {
        let toml_config = toml! {
            [headers_for_env]
            "staging"."*".Content-Security-Policy = "default-src https: 'self'; connect-src 'self' api.staging.example.com;"
            "staging"."/admin/*".X-Robots-Tag = "noindex"
            "production"."*".Content-Security-Policy = "default-src https: 'self'; connect-src 'self' api.example.com;"
        };

        let parsed_config = toml_config.try_into::<HerokuWebServerConfig>().unwrap();
        assert_eq!(parsed_config.headers, None);

        // Outer env terms preserve TOML document order (staging, then production).
        // Inner path matchers are BTreeMap-sorted ("*" sorts before "/admin/*").
        assert_eq!(
            parsed_config.headers_for_env,
            Some(vec![
                EnvMatchedHeader {
                    env_matcher: String::from("staging"),
                    path_matcher: String::from("*"),
                    key: String::from("Content-Security-Policy"),
                    value: String::from(
                        "default-src https: 'self'; connect-src 'self' api.staging.example.com;"
                    )
                },
                EnvMatchedHeader {
                    env_matcher: String::from("staging"),
                    path_matcher: String::from("/admin/*"),
                    key: String::from("X-Robots-Tag"),
                    value: String::from("noindex")
                },
                EnvMatchedHeader {
                    env_matcher: String::from("production"),
                    path_matcher: String::from("*"),
                    key: String::from("Content-Security-Policy"),
                    value: String::from(
                        "default-src https: 'self'; connect-src 'self' api.example.com;"
                    )
                },
            ])
        );
    }
}
