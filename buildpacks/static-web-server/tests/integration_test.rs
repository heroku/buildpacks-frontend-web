// Required due to: https://github.com/rust-lang/rust/issues/95513
#![allow(unused_crate_dependencies)]
#![allow(clippy::unwrap_used)]

use libcnb_test::{assert_contains, assert_contains_match, ContainerConfig};
use test_support::{
    assert_web_response, retry, start_container, static_web_server_integration_test,
    DEFAULT_RETRIES, DEFAULT_RETRY_DELAY,
};

#[test]
#[ignore = "integration test"]
fn default_behavior() {
    static_web_server_integration_test("./fixtures/no_project_toml", |ctx| {
        assert_contains!(ctx.pack_stdout, "Static Web Server");
        start_container(
            &ctx,
            &mut ContainerConfig::new(),
            |_container, socket_addr| {
                let response_result = retry(DEFAULT_RETRIES, DEFAULT_RETRY_DELAY, || {
                    ureq::get(&format!("http://{socket_addr}"))
                        .call()
                        .map_err(Box::new)
                });
                match response_result {
                    Ok(response) => {
                        assert_eq!(response.status(), 200);
                        let h = response
                            .headers()
                            .get("Content-Type")
                            .and_then(|v| v.to_str().ok())
                            .unwrap_or_default();
                        assert_contains!(h, "text/html");
                        let response_body = response.into_body().read_to_string().unwrap();
                        assert_contains!(response_body, "Welcome to CNB Static Web Server Test!");
                    }
                    Err(error) => {
                        panic!("should respond 200 ok, but got other error: {error:?}");
                    }
                }
            },
        );
    });
}

#[test]
#[ignore = "integration test"]
fn build_command() {
    static_web_server_integration_test("./fixtures/build_command", |ctx| {
        assert_contains!(ctx.pack_stdout, "Static Web Server");
        start_container(
            &ctx,
            &mut ContainerConfig::new(),
            |_container, socket_addr| {
                // Test for successful response
                let response = retry(DEFAULT_RETRIES, DEFAULT_RETRY_DELAY, || {
                    ureq::get(&format!("http://{socket_addr}/"))
                        .call()
                        .map_err(Box::new)
                })
                .unwrap();
                let response_status = response.status();
                assert_eq!(response_status, 200);
                let response_body = response.into_body().read_to_string().unwrap();
                assert_contains!(
                    response_body,
                    "Welcome to CNB Static Web Server Build Command Test!"
                );

                // Test for default Not Found response
                let response = retry(DEFAULT_RETRIES, DEFAULT_RETRY_DELAY, || {
                    ureq::get(&format!("http://{socket_addr}/test-output.txt"))
                        .call()
                        .map_err(Box::new)
                })
                .unwrap();
                let response_status = response.status();
                assert_eq!(response_status, 200);
                let response_body = response.into_body().read_to_string().unwrap();
                assert_contains!(response_body, "Build Command Output Test!");
            },
        );
    });
}

#[test]
#[ignore = "integration test"]
fn custom_doc_root() {
    static_web_server_integration_test("./fixtures/custom_doc_root", |ctx| {
        assert_contains!(ctx.pack_stdout, "Static Web Server");
        assert_web_response(&ctx, "Welcome to CNB Static Web Server Doc Root Test!");
    });
}

#[test]
#[ignore = "integration test"]
fn custom_index() {
    static_web_server_integration_test("./fixtures/custom_index", |ctx| {
        assert_contains!(ctx.pack_stdout, "Static Web Server");
        assert_web_response(&ctx, "Welcome to CNB Static Web Server Custom Index Test!");
    });
}

#[test]
#[ignore = "integration test"]
fn top_level_doc_root() {
    static_web_server_integration_test("./fixtures/top_level_doc_root", |ctx| {
        assert_contains!(ctx.pack_stdout, "Static Web Server");
        start_container(
            &ctx,
            &mut ContainerConfig::new(),
            |_container, socket_addr| {
                let response_result = retry(DEFAULT_RETRIES, DEFAULT_RETRY_DELAY, || {
                    ureq::get(&format!("http://{socket_addr}/"))
                        .call()
                        .map_err(Box::new)
                });
                match response_result {
                    Ok(response) => {
                        assert_eq!(response.status(), 200);
                        let h = response
                            .headers()
                            .get("Content-Type")
                            .and_then(|v| v.to_str().ok())
                            .unwrap_or_default();
                        assert_contains!(h, "text/html");
                        let response_body = response.into_body().read_to_string().unwrap();
                        assert_contains!(
                            response_body,
                            "Welcome to CNB Static Web Server Top-level Doc Root Test!"
                        );
                    }
                    Err(error) => {
                        panic!("should respond 200 ok, but got other error: {error:?}");
                    }
                }

                let response = retry(DEFAULT_RETRIES, DEFAULT_RETRY_DELAY, || {
                    ureq::get(&format!("http://{socket_addr}/non-existent-path"))
                        .config()
                        .http_status_as_error(false)
                        .build()
                        .call()
                        .map_err(Box::new)
                })
                .unwrap();
                assert_eq!(response.status(), 404);
                let h = response
                    .headers()
                    .get("Content-Type")
                    .and_then(|v| v.to_str().ok())
                    .unwrap_or_default();
                assert_contains!(h, "text/html");
                let response_body = response.into_body().read_to_string().unwrap();
                assert_contains!(response_body, "Custom 404");
            },
        );
    });
}

#[test]
#[ignore = "integration test"]
#[allow(clippy::too_many_lines)]
fn custom_headers() {
    static_web_server_integration_test("./fixtures/custom_headers", |ctx| {
        assert_contains!(ctx.pack_stdout, "Static Web Server");
        start_container(
            &ctx,
            &mut ContainerConfig::new(),
            |_container, socket_addr| {
                let response = retry(DEFAULT_RETRIES, DEFAULT_RETRY_DELAY, || {
                    ureq::get(&format!("http://{socket_addr}/"))
                        .call()
                        .map_err(Box::new)
                })
                .unwrap();
                let h = response
                    .headers()
                    .get("X-Global")
                    .and_then(|v| v.to_str().ok())
                    .unwrap_or_default();
                assert_contains!(h, "Hello");
                let h = response
                    .headers()
                    .get("Content-Security-Policy")
                    .and_then(|v| v.to_str().ok())
                    .unwrap_or_default();
                assert_contains!(
                    h,
                    "default-src https: 'self'; connect-src 'self' api.staging.example.com;"
                );
                let h = response
                    .headers()
                    .get("X-Only-Default")
                    .and_then(|v| v.to_str().ok())
                    .unwrap_or_default();
                assert_contains!(h, "Hiii");
                assert!(
                    !response.headers().contains_key("X-Only-HTML"),
                    "should not include X-Only-HTML header"
                );

                let response = retry(DEFAULT_RETRIES, DEFAULT_RETRY_DELAY, || {
                    ureq::get(&format!("http://{socket_addr}/page2.html"))
                        .call()
                        .map_err(Box::new)
                })
                .unwrap();
                let h = response
                    .headers()
                    .get("X-Global")
                    .and_then(|v| v.to_str().ok())
                    .unwrap_or_default();
                assert_contains!(h, "Hello");
                let h = response
                    .headers()
                    .get("Content-Security-Policy")
                    .and_then(|v| v.to_str().ok())
                    .unwrap_or_default();
                assert_contains!(
                    h,
                    "default-src https: 'self'; connect-src 'self' api.staging.example.com;"
                );
                let h = response
                    .headers()
                    .get("X-Only-HTML")
                    .and_then(|v| v.to_str().ok())
                    .unwrap_or_default();
                assert_contains!(h, "Hi");
                assert!(
                    !response.headers().contains_key("X-Only-Default"),
                    "should not include X-Only-Default header"
                );
            },
        );

        // WEB_ENV=staging applies the staging `headers_for_env` headers.
        start_container(
            &ctx,
            ContainerConfig::new().env("WEB_ENV", "staging"),
            |_container, socket_addr| {
                let response = retry(DEFAULT_RETRIES, DEFAULT_RETRY_DELAY, || {
                    ureq::get(&format!("http://{socket_addr}/"))
                        .call()
                        .map_err(Box::new)
                })
                .unwrap();
                let h = response
                    .headers()
                    .get("Content-Security-Policy")
                    .and_then(|v| v.to_str().ok())
                    .unwrap_or_default();
                assert_contains!(h, "api.staging.example.com");
                // Env-matched headers override the build-time `headers` value for the same key.
                let h = response
                    .headers()
                    .get("X-Global")
                    .and_then(|v| v.to_str().ok())
                    .unwrap_or_default();
                assert_contains!(h, "Hello-Staging");
            },
        );

        // WEB_ENV=production applies the production `headers_for_env` headers.
        start_container(
            &ctx,
            ContainerConfig::new().env("WEB_ENV", "production"),
            |_container, socket_addr| {
                let response = retry(DEFAULT_RETRIES, DEFAULT_RETRY_DELAY, || {
                    ureq::get(&format!("http://{socket_addr}/"))
                        .call()
                        .map_err(Box::new)
                })
                .unwrap();
                let h = response
                    .headers()
                    .get("Content-Security-Policy")
                    .and_then(|v| v.to_str().ok())
                    .unwrap_or_default();
                assert_contains!(h, "api.example.com");
                assert!(
                    !h.contains("staging"),
                    "production Content-Security-Policy must not contain the staging host"
                );
                // The production env does not override X-Global, so the build-time value stands.
                let h = response
                    .headers()
                    .get("X-Global")
                    .and_then(|v| v.to_str().ok())
                    .unwrap_or_default();
                assert_contains!(h, "Hello");

                let response = retry(DEFAULT_RETRIES, DEFAULT_RETRY_DELAY, || {
                    ureq::get(&format!("http://{socket_addr}/page2.html"))
                        .call()
                        .map_err(Box::new)
                })
                .unwrap();
                let h = response
                    .headers()
                    .get("X-Global")
                    .and_then(|v| v.to_str().ok())
                    .unwrap_or_default();
                assert_contains!(h, "Hello-in-prod-page-2");
                let h = response
                    .headers()
                    .get("Content-Security-Policy")
                    .and_then(|v| v.to_str().ok())
                    .unwrap_or_default();
                assert_contains!(
                    h,
                    "default-src https: 'self'; connect-src 'self' api.example.com;"
                );
                let h = response
                    .headers()
                    .get("X-Only-HTML")
                    .and_then(|v| v.to_str().ok())
                    .unwrap_or_default();
                assert_contains!(h, "Hi");
                assert!(
                    !response.headers().contains_key("X-Only-Default"),
                    "should not include X-Only-Default header"
                );
            },
        );
    });
}

#[test]
#[ignore = "integration test"]
fn custom_errors() {
    static_web_server_integration_test("./fixtures/custom_errors", |ctx| {
        assert_contains!(ctx.pack_stdout, "Static Web Server");
        start_container(
            &ctx,
            &mut ContainerConfig::new(),
            |_container, socket_addr| {
                let response = retry(DEFAULT_RETRIES, DEFAULT_RETRY_DELAY, || {
                    ureq::get(&format!("http://{socket_addr}/non-existent-path"))
                        .config()
                        .http_status_as_error(false)
                        .build()
                        .call()
                        .map_err(Box::new)
                })
                .unwrap();
                assert_eq!(response.status(), 404);
                let h = response
                    .headers()
                    .get("Content-Type")
                    .and_then(|v| v.to_str().ok())
                    .unwrap_or_default();
                assert_contains!(h, "text/html");
                let response_body = response.into_body().read_to_string().unwrap();
                assert_contains!(response_body, "Custom 404");

                let response_from_negated_path_regexp =
                    retry(DEFAULT_RETRIES, DEFAULT_RETRY_DELAY, || {
                        ureq::get(&format!("http://{socket_addr}/assets/non-existent-path"))
                            .config()
                            .http_status_as_error(false)
                            .build()
                            .call()
                            .map_err(Box::new)
                    })
                    .unwrap();
                assert_eq!(response_from_negated_path_regexp.status(), 404);
                let h = response_from_negated_path_regexp
                    .headers()
                    .get("Content-Type")
                    .and_then(|v| v.to_str().ok())
                    .unwrap_or_default();
                assert_contains!(h, "text/html");
                let response_body = response_from_negated_path_regexp
                    .into_body()
                    .read_to_string()
                    .unwrap();
                assert_contains!(response_body, "404 Not Found");
            },
        );
    });
}

#[test]
#[ignore = "integration test"]
fn client_side_routing() {
    static_web_server_integration_test("./fixtures/client_side_routing", |ctx| {
        assert_contains!(ctx.pack_stdout, "Static Web Server");
        start_container(
            &ctx,
            &mut ContainerConfig::new(),
            |_container, socket_addr| {
                let response_result = retry(DEFAULT_RETRIES, DEFAULT_RETRY_DELAY, || {
                    ureq::get(&format!("http://{socket_addr}/non-existent-path"))
                        .call()
                        .map_err(Box::new)
                });
                match response_result {
                    Ok(response) => {
                        assert_eq!(response.status(), 200);
                        let h = response
                            .headers()
                            .get("Content-Type")
                            .and_then(|v| v.to_str().ok())
                            .unwrap_or_default();
                        assert_contains!(h, "text/html");
                        let response_body = response.into_body().read_to_string().unwrap();
                        assert_contains!(
                            response_body,
                            "Welcome to CNB Static Web Server Client Side Routing Test!"
                        );
                    }
                    Err(error) => {
                        panic!("should respond 200 ok, but got other error: {error:?}");
                    }
                }
            },
        );
    });
}

#[test]
#[ignore = "integration test"]
fn runtime_configuration_custom() {
    static_web_server_integration_test("./fixtures/runtime_config", |ctx| {
        assert_contains!(ctx.pack_stdout, "Static Web Server");
        start_container(
            &ctx,
            ContainerConfig::new().env(
                "PUBLIC_WEB_INTEGRATION_TEST",
                "runtime-config-via-container-env",
            ),
            |container, socket_addr| {
                let response_result = retry(DEFAULT_RETRIES, DEFAULT_RETRY_DELAY, || {
                    ureq::get(&format!("http://{socket_addr}/"))
                        .call()
                        .map_err(Box::new)
                });
                match response_result {
                    Ok(response) => {
                        let response_body = response.into_body().read_to_string().unwrap();
                        assert_contains!(
                            response_body,
                            r#"data-public_web_integration_test="runtime-config-via-container-env""#
                        );
                    }
                    Err(error) => {
                        panic!("should respond 200 Ok, but received: {error:?}");
                    }
                }
                let response_result = retry(DEFAULT_RETRIES, DEFAULT_RETRY_DELAY, || {
                    ureq::get(&format!("http://{socket_addr}/subsection/"))
                        .call()
                        .map_err(Box::new)
                });
                match response_result {
                    Ok(response) => {
                        let response_body = response.into_body().read_to_string().unwrap();
                        assert_contains!(
                            response_body,
                            r#"data-public_web_integration_test="runtime-config-via-container-env""#
                        );
                    }
                    Err(error) => {
                        panic!("should respond 200 Ok, but received: {error:?}");
                    }
                }

                let log_output = container.logs_now();
                assert_contains!(
                    log_output.stderr,
                    "Runtime configuration written into 'public/index.html'"
                );
                assert_contains!(
                    log_output.stderr,
                    "Runtime configuration written into 'public/subsection/index.html'"
                );
                assert_contains!(
                    log_output.stderr,
                    "Runtime configuration skipping 'public/non-existent.html'"
                );
                assert_contains!(
                    log_output.stderr,
                    "Runtime configuration written into 'public/subsection/subsubsection/index.html'"
                );
                assert_contains!(
                    log_output.stderr,
                    "Runtime configuration written into 'public/subsection/subsubsection/second.html'"
                );
                assert_contains!(
                    log_output.stderr,
                    "Runtime configuration written into 'public/subsection/subsubsection/subsubsubsection/index.html'"
                );
            },
        );
    });
}

#[test]
#[ignore = "integration test"]
fn runtime_configuration_default() {
    static_web_server_integration_test("./fixtures/no_project_toml", |ctx| {
        assert_contains!(ctx.pack_stdout, "Static Web Server");
        start_container(
            &ctx,
            ContainerConfig::new().env(
                "PUBLIC_WEB_INTEGRATION_TEST",
                "runtime-config-via-container-env",
            ),
            |_container, socket_addr| {
                let response_result = retry(DEFAULT_RETRIES, DEFAULT_RETRY_DELAY, || {
                    ureq::get(&format!("http://{socket_addr}/"))
                        .call()
                        .map_err(Box::new)
                });
                match response_result {
                    Ok(response) => {
                        let response_body = response.into_body().read_to_string().unwrap();
                        assert_contains!(
                            response_body,
                            r#"data-public_web_integration_test="runtime-config-via-container-env""#
                        );
                    }
                    Err(error) => {
                        panic!("should respond 200 Ok, but received: {error:?}");
                    }
                }
            },
        );
    });
}

#[test]
#[ignore = "integration test"]
fn caddy_csp_nonce() {
    static_web_server_integration_test("./fixtures/caddy_csp_nonce", |ctx| {
        assert_contains!(ctx.pack_stdout, "Static Web Server");
        start_container(
            &ctx,
            &mut ContainerConfig::new(),
            |container, socket_addr| {
                let response_result = retry(DEFAULT_RETRIES, DEFAULT_RETRY_DELAY, || {
                    ureq::get(&format!("http://{socket_addr}"))
                        .call()
                        .map_err(Box::new)
                });
                match response_result {
                    Ok(response) => {
                        assert_eq!(response.status(), 200);
                        let h = response
                            .headers()
                            .get("Content-Security-Policy")
                            .and_then(|v| v.to_str().ok())
                            .unwrap_or_default();
                        assert_contains_match!(h, "nonce-[0-9a-f-]+");
                        let response_body = response.into_body().read_to_string().unwrap();
                        assert_contains_match!(response_body, r#"nonce="[0-9a-f-]+""#);
                    }
                    Err(error) => {
                        let logs = container.logs_now();
                        eprint!("Server logs: {logs}");
                        panic!("should respond 200 ok, but got other error: {error:?}");
                    }
                }
            },
        );
    });
}

#[test]
#[ignore = "integration test"]
fn caddy_clean_urls() {
    static_web_server_integration_test("./fixtures/caddy_clean_urls", |ctx| {
        assert_contains!(ctx.pack_stdout, "Static Web Server");
        start_container(
            &ctx,
            &mut ContainerConfig::new(),
            |container, socket_addr| {
                let index_response_result = retry(DEFAULT_RETRIES, DEFAULT_RETRY_DELAY, || {
                    ureq::get(&format!("http://{socket_addr}"))
                        .call()
                        .map_err(Box::new)
                });
                match index_response_result {
                    Ok(response) => {
                        assert_eq!(response.status(), 200);
                        let response_body = response.into_body().read_to_string().unwrap();
                        assert_contains!(response_body, "Clean URLs Test");
                    }
                    Err(error) => {
                        let logs = container.logs_now();
                        eprint!("Server logs: {logs}");
                        panic!("should respond 200 ok, but got other error: {error:?}");
                    }
                }
                let other_response_result = retry(DEFAULT_RETRIES, DEFAULT_RETRY_DELAY, || {
                    ureq::get(&format!("http://{socket_addr}/other"))
                        .call()
                        .map_err(Box::new)
                });
                match other_response_result {
                    Ok(response) => {
                        assert_eq!(response.status(), 200);
                        let response_body = response.into_body().read_to_string().unwrap();
                        assert_contains!(response_body, "Clean URLs (Other) Test");
                    }
                    Err(error) => {
                        let logs = container.logs_now();
                        eprint!("Server logs: {logs}");
                        panic!("should respond 200 ok, but got other error: {error:?}");
                    }
                }
                let nested_response_result = retry(DEFAULT_RETRIES, DEFAULT_RETRY_DELAY, || {
                    ureq::get(&format!("http://{socket_addr}/nested"))
                        .call()
                        .map_err(Box::new)
                });
                match nested_response_result {
                    Ok(response) => {
                        assert_eq!(response.status(), 200);
                        let response_body = response.into_body().read_to_string().unwrap();
                        assert_contains!(response_body, "Clean URLs (Nested) Test");
                    }
                    Err(error) => {
                        let logs = container.logs_now();
                        eprint!("Server logs: {logs}");
                        panic!("should respond 200 ok, but got other error: {error:?}");
                    }
                }
                let nested_second_response_result =
                    retry(DEFAULT_RETRIES, DEFAULT_RETRY_DELAY, || {
                        ureq::get(&format!("http://{socket_addr}/nested/second"))
                            .call()
                            .map_err(Box::new)
                    });
                match nested_second_response_result {
                    Ok(response) => {
                        assert_eq!(response.status(), 200);
                        let response_body = response.into_body().read_to_string().unwrap();
                        assert_contains!(response_body, "Clean URLs (Nested Second) Test");
                    }
                    Err(error) => {
                        let logs = container.logs_now();
                        eprint!("Server logs: {logs}");
                        panic!("should respond 200 ok, but got other error: {error:?}");
                    }
                }
                let nested_deeper_response_result =
                    retry(DEFAULT_RETRIES, DEFAULT_RETRY_DELAY, || {
                        ureq::get(&format!("http://{socket_addr}/nested/deeper"))
                            .call()
                            .map_err(Box::new)
                    });
                match nested_deeper_response_result {
                    Ok(response) => {
                        assert_eq!(response.status(), 200);
                        let response_body = response.into_body().read_to_string().unwrap();
                        assert_contains!(response_body, "Clean URLs (Nested Deeper) Test");
                    }
                    Err(error) => {
                        let logs = container.logs_now();
                        eprint!("Server logs: {logs}");
                        panic!("should respond 200 ok, but got other error: {error:?}");
                    }
                }
            },
        );
    });
}

#[test]
#[ignore = "integration test"]
fn caddy_access_logs() {
    static_web_server_integration_test("./fixtures/caddy_access_logs", |ctx| {
        assert_contains!(ctx.pack_stdout, "Static Web Server");
        start_container(
            &ctx,
            &mut ContainerConfig::new(),
            |container, socket_addr| {
                let response_result = retry(DEFAULT_RETRIES, DEFAULT_RETRY_DELAY, || {
                    ureq::get(&format!("http://{socket_addr}"))
                        .call()
                        .map_err(Box::new)
                });
                match response_result {
                    Ok(response) => {
                        assert_eq!(response.status(), 200);
                        let logs = container.logs_now().to_string();
                        assert_contains!(logs, "\"logger\":\"http.log.access.public\"");
                    }
                    Err(error) => {
                        let logs = container.logs_now();
                        eprint!("Server logs: {logs}");
                        panic!("should respond 200 ok, but got other error: {error:?}");
                    }
                }
            },
        );
    });
}

#[test]
#[ignore = "integration test"]
fn caddy_basic_auth() {
    static_web_server_integration_test("./fixtures/caddy_basic_auth", |ctx| {
        assert_contains!(ctx.pack_stdout, "Static Web Server");
        start_container(
            &ctx,
            ContainerConfig::new()
                .env("WEB_BASIC_AUTH_USERNAME", "visitor")
                .env(
                    "WEB_BASIC_AUTH_PASSWORD_BCRYPT",
                    // bcrypt password hash generated with
                    //   htpasswd -bnBC 10 "" openseasame | tr -d ':\n'
                    "$2y$10$Uc4licEvYDo2DqtNnTkfV.o0Bvr4Sqw0Vpdh7UMrmkqwTZ92EMkZ6",
                ),
            |container, socket_addr| {
                let response = retry(DEFAULT_RETRIES, DEFAULT_RETRY_DELAY, || {
                    ureq::get(&format!("http://{socket_addr}"))
                        .config()
                        .http_status_as_error(false)
                        .build()
                        .call()
                        .map_err(Box::new)
                })
                .unwrap();
                assert_eq!(response.status(), 401);

                let auth_response_result = retry(DEFAULT_RETRIES, DEFAULT_RETRY_DELAY, || {
                    ureq::get(&format!("http://{socket_addr}"))
                        .header(
                            "Authorization",
                            // encoded basic auth data generated with that password:
                            //   echo -n 'visitor:openseasame' | base64
                            "Basic dmlzaXRvcjpvcGVuc2Vhc2FtZQ==",
                        )
                        .call()
                        .map_err(Box::new)
                });
                match auth_response_result {
                    Ok(response) => {
                        assert_eq!(response.status(), 200);
                        let h = response
                            .headers()
                            .get("Content-Type")
                            .and_then(|v| v.to_str().ok())
                            .unwrap_or_default();
                        assert_contains!(h, "text/html");
                        let response_body = response.into_body().read_to_string().unwrap();
                        assert_contains!(
                            response_body,
                            "Welcome to CNB Static Web Server Basic Auth Test!"
                        );
                    }
                    Err(error) => {
                        let logs = container.logs_now();
                        eprint!("Server logs: {logs}");
                        panic!("should respond 200 ok, but got other error: {error:?}");
                    }
                }
            },
        );
        // Check with runtime var disabling auth.
        start_container(
            &ctx,
            ContainerConfig::new()
                .env("WEB_BASIC_AUTH_DISABLED", "true")
                .env("WEB_BASIC_AUTH_USERNAME", "visitor")
                .env(
                    "WEB_BASIC_AUTH_PASSWORD_BCRYPT",
                    // bcrypt password hash generated with
                    //   htpasswd -bnBC 10 "" openseasame | tr -d ':\n'
                    "$2y$10$Uc4licEvYDo2DqtNnTkfV.o0Bvr4Sqw0Vpdh7UMrmkqwTZ92EMkZ6",
                ),
            |container, socket_addr| {
                let response_result = retry(DEFAULT_RETRIES, DEFAULT_RETRY_DELAY, || {
                    ureq::get(&format!("http://{socket_addr}"))
                        .call()
                        .map_err(Box::new)
                });
                match response_result {
                    Ok(response) => {
                        assert_eq!(response.status(), 200);
                        let h = response
                            .headers()
                            .get("Content-Type")
                            .and_then(|v| v.to_str().ok())
                            .unwrap_or_default();
                        assert_contains!(h, "text/html");
                        let response_body = response.into_body().read_to_string().unwrap();
                        assert_contains!(
                            response_body,
                            "Welcome to CNB Static Web Server Basic Auth Test!"
                        );
                    }
                    Err(error) => {
                        let logs = container.logs_now();
                        eprint!("Server logs: {logs}");
                        panic!("should respond 200 ok, but got other error: {error:?}");
                    }
                }
            },
        );
    });
}

#[test]
#[ignore = "integration test"]
fn caddy_static_responses() {
    static_web_server_integration_test("./fixtures/caddy_static_responses", |ctx| {
        assert_contains!(ctx.pack_stdout, "Static Web Server");
        start_container(
            &ctx,
            &mut ContainerConfig::new(),
            |_container, socket_addr| {
                // Prevent following redirects, so that we can test them!
                let ureq_agent: ureq::Agent = ureq::Agent::config_builder()
                    .max_redirects(0)
                    .build()
                    .into();

                let response = retry(DEFAULT_RETRIES, DEFAULT_RETRY_DELAY, || {
                    ureq_agent
                        .get(&format!("http://{socket_addr}"))
                        .call()
                        .map_err(Box::new)
                })
                .unwrap();
                assert_eq!(response.status(), 200);
                let response_body = response.into_body().read_to_string().unwrap();
                assert_contains!(response_body, "Static Responses Test");

                let response = ureq_agent
                    .get(&format!("http://{socket_addr}/blog/something-special"))
                    .call()
                    .unwrap();
                assert_eq!(response.status(), 301);
                let h = response
                    .headers()
                    .get("Location")
                    .and_then(|v| v.to_str().ok())
                    .unwrap_or_default();
                assert_contains!(h, "https://127.0.0.1/new-blog/something-special");

                let response = ureq_agent
                    .get(&format!("http://{socket_addr}/a-test-path?m=hello"))
                    .header("Host", "original.example.com")
                    .call()
                    .unwrap();
                assert_eq!(response.status(), 301);
                let h = response
                    .headers()
                    .get("Location")
                    .and_then(|v| v.to_str().ok())
                    .unwrap_or_default();
                assert_contains!(h, "https://new.example.com/a-test-path?m=hello");
                let h = response
                    .headers()
                    .get("X-Redirected-From")
                    .and_then(|v| v.to_str().ok())
                    .unwrap_or_default();
                assert_contains!(h, "original.example.com");

                let response = ureq_agent
                    .get(&format!("http://{socket_addr}/blog/something-special"))
                    .header("Host", "original.example.com")
                    .call()
                    .unwrap();
                assert_eq!(response.status(), 301);
                let h = response
                    .headers()
                    .get("Location")
                    .and_then(|v| v.to_str().ok())
                    .unwrap_or_default();
                assert_contains!(h, "https://original.example.com/new-blog/something-special");

                let response = ureq_agent
                    .get(&format!("http://{socket_addr}/combined.html"))
                    .header("Host", "combined.example.com")
                    .call()
                    .unwrap();
                assert_eq!(response.status(), 200);
                let response_body = response.into_body().read_to_string().unwrap();
                assert_eq!(response_body, "Combined matcher response");

                let response = ureq_agent
                    .get(&format!("http://{socket_addr}"))
                    .header("Host", "combined.example.com")
                    .call()
                    .unwrap();
                assert_eq!(response.status(), 200);
                let response_body = response.into_body().read_to_string().unwrap();
                assert_contains!(response_body, "Static Responses Test");

                let response = ureq_agent
                    .get(&format!("http://{socket_addr}/combined.html"))
                    .header("Host", "other.example.com")
                    .call()
                    .unwrap();
                assert_eq!(response.status(), 200);
                let response_body = response.into_body().read_to_string().unwrap();
                assert_contains!(response_body, "Combined Matcher Fallback");

                let response = ureq_agent
                    .get(&format!("http://{socket_addr}"))
                    .header("Host", "other.example.com")
                    .call()
                    .unwrap();
                assert_eq!(response.status(), 200);
                let response_body = response.into_body().read_to_string().unwrap();
                assert_contains!(response_body, "Static Responses Test");
            },
        );
    });
}

#[test]
#[ignore = "integration test"]
fn caddy_templates_and_runtime_config() {
    static_web_server_integration_test("./fixtures/caddy_templates_and_runtime_config", |ctx| {
        assert_contains!(ctx.pack_stdout, "Static Web Server");
        start_container(
            &ctx,
            ContainerConfig::new().env(
                "PUBLIC_WEB_INTEGRATION_TEST",
                "runtime-config-via-container-env",
            ),
            |container, socket_addr| {
                let response_result = retry(DEFAULT_RETRIES, DEFAULT_RETRY_DELAY, || {
                    ureq::get(&format!("http://{socket_addr}"))
                        .call()
                        .map_err(Box::new)
                });
                match response_result {
                    Ok(response) => {
                        assert_eq!(response.status(), 200);
                        let response_body = response.into_body().read_to_string().unwrap();
                        assert_contains!(
                            response_body,
                            r#"data-public_web_integration_test="runtime-config-via-container-env""#
                        );
                        assert_contains!(
                            response_body,
                            r#"data-template-variable="value-from-template-variable""#
                        );
                    }
                    Err(error) => {
                        let logs = container.logs_now();
                        eprint!("Server logs: {logs}");
                        panic!("should respond 200 ok, but got other error: {error:?}");
                    }
                }
            },
        );
    });
}

#[test]
#[ignore = "integration test"]
fn web_server_installation_and_caching() {
    static_web_server_integration_test("./fixtures/no_project_toml", |ctx| {
        // First build: artifact downloaded, verified, and installed.
        assert_contains!(
            ctx.pack_stdout,
            "Downloading web server from https://github.com/caddyserver/caddy/releases/download/v"
        );
        assert_contains!(ctx.pack_stdout, "Verifying web server checksum");
        // Sanity-check the invalidate branch is not taken on a fresh build.
        assert!(
            !ctx.pack_stdout.contains("Invalidating cached web server"),
            "first build should not invalidate a cache that does not exist; stdout was:\n{}",
            ctx.pack_stdout,
        );

        // Rebuild without changing the artifact: cache should hit.
        let config = ctx.config.clone();
        ctx.rebuild(config, |rebuilt| {
            assert_contains!(rebuilt.pack_stdout, "Using cached web server");
            assert!(
                !rebuilt.pack_stdout.contains("Downloading web server from"),
                "cached rebuild should not redownload; stdout was:\n{}",
                rebuilt.pack_stdout,
            );
        });
    });
}
