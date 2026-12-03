/// Ruby SDK Generator Module
mod generator;

pub use generator::Ruby;

#[cfg(test)]
mod tests {
    use crate::ruby::generator::Ruby;
    use std::fs;
    use std::path::Path;
    use tempfile::Builder;
    use xdk_lib::Result;
    use xdk_lib::generator::generate;
    use xdk_openapi::{OpenApi, OpenApiContextGuard, parse_json_file};

    fn create_output_dir() -> tempfile::TempDir {
        Builder::new()
            .prefix("ruby_test_output")
            .tempdir()
            .expect("Failed to create temporary directory")
    }

    fn verify_sdk_structure(output_dir: &Path) {
        assert!(
            output_dir.join("xdk.gemspec").exists(),
            "xdk.gemspec should exist"
        );
        assert!(output_dir.join("Gemfile").exists(), "Gemfile should exist");
        assert!(
            output_dir.join("Rakefile").exists(),
            "Rakefile should exist"
        );
        assert!(
            output_dir.join("README.md").exists(),
            "README.md should exist"
        );
        assert!(
            output_dir.join("lib/xdk.rb").exists(),
            "lib/xdk.rb should exist"
        );
        assert!(
            output_dir.join("lib/xdk/version.rb").exists(),
            "lib/xdk/version.rb should exist"
        );
        assert!(
            output_dir.join("lib/xdk/client.rb").exists(),
            "lib/xdk/client.rb should exist"
        );
        assert!(
            output_dir.join("lib/xdk/http_client.rb").exists(),
            "lib/xdk/http_client.rb should exist"
        );
        assert!(
            output_dir.join("lib/xdk/oauth1.rb").exists(),
            "lib/xdk/oauth1.rb should exist"
        );
        assert!(
            output_dir.join("lib/xdk/oauth2_pkce.rb").exists(),
            "lib/xdk/oauth2_pkce.rb should exist"
        );
        assert!(
            output_dir.join("lib/xdk/paginator.rb").exists(),
            "lib/xdk/paginator.rb should exist"
        );
        assert!(
            output_dir.join("lib/xdk/streaming.rb").exists(),
            "lib/xdk/streaming.rb should exist"
        );
        assert!(
            output_dir.join("test/test_helper.rb").exists(),
            "test/test_helper.rb should exist"
        );
        assert!(
            output_dir.join("test/core_test.rb").exists(),
            "test/core_test.rb should exist"
        );
    }

    fn setup_generator_and_generate(openapi: &OpenApi, output_dir: &Path) -> Result<()> {
        generate(Ruby, openapi, output_dir, "0.1.0")
    }

    #[test]
    fn test_simple_openapi() {
        let dir = create_output_dir();
        let _guard = OpenApiContextGuard::new();
        let openapi = parse_json_file("../tests/openapi/simple.json").unwrap();
        let result = setup_generator_and_generate(&openapi, dir.path());
        assert!(result.is_ok(), "Failed to generate Ruby SDK: {:?}", result);
        verify_sdk_structure(dir.path());
        assert!(dir.path().join("lib/xdk/clients/posts_client.rb").exists());
    }

    #[test]
    fn test_version_and_user_agent() {
        let dir = create_output_dir();
        let _guard = OpenApiContextGuard::new();
        let openapi = parse_json_file("../tests/openapi/simple.json").unwrap();
        generate(Ruby, &openapi, dir.path(), "1.2.3-beta.1").unwrap();

        let version_rb = fs::read_to_string(dir.path().join("lib/xdk/version.rb")).unwrap();
        assert!(version_rb.contains("VERSION = \"1.2.3.beta.1\""));
        assert!(version_rb.contains("USER_AGENT = \"xdk-ruby/1.2.3-beta.1\""));
    }

    #[test]
    fn test_operation_id_maps_to_method_name() {
        let dir = create_output_dir();
        let _guard = OpenApiContextGuard::new();
        let openapi =
            parse_json_file("../tests/openapi/operation_id_maps_to_function_name.json").unwrap();
        generate(Ruby, &openapi, dir.path(), "0.1.0").unwrap();
        let client =
            fs::read_to_string(dir.path().join("lib/xdk/clients/communities_client.rb")).unwrap();
        assert!(client.contains("def search("));
    }

    #[test]
    fn test_write_auth_and_unauthenticated_pagination() {
        let dir = create_output_dir();
        let _guard = OpenApiContextGuard::new();
        let spec_json = r#"{
            "openapi": "3.0.0",
            "info": { "title": "Auth & Pagination Test", "version": "1.0.0" },
            "components": {
                "securitySchemes": {
                    "BearerToken": { "type": "http", "scheme": "bearer" },
                    "OAuth2UserToken": { "type": "oauth2", "flows": {} },
                    "UserToken": { "type": "http", "scheme": "OAuth" }
                }
            },
            "paths": {
                "/2/items": {
                    "post": {
                        "tags": ["Items"],
                        "operationId": "createItem",
                        "security": [
                            { "BearerToken": [] },
                            { "OAuth2UserToken": ["tweet.write"] },
                            { "UserToken": [] }
                        ],
                        "responses": {
                            "200": {
                                "description": "ok",
                                "content": {
                                    "application/json": {
                                        "schema": { "type": "object", "properties": { "id": { "type": "string" } } }
                                    }
                                }
                            }
                        }
                    },
                    "get": {
                        "tags": ["Items"],
                        "operationId": "listPublicItems",
                        "parameters": [
                            {
                                "name": "pagination_token",
                                "in": "query",
                                "required": false,
                                "schema": { "type": "string" }
                            }
                        ],
                        "responses": {
                            "200": {
                                "description": "ok",
                                "content": {
                                    "application/json": {
                                        "schema": { "type": "object", "properties": { "data": { "type": "array", "items": { "type": "string" } } } }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }"#;
        let openapi = xdk_openapi::parse_json(spec_json).unwrap();
        generate(Ruby, &openapi, dir.path(), "0.1.0").unwrap();
        let items_client =
            fs::read_to_string(dir.path().join("lib/xdk/clients/items_client.rb")).unwrap();
        assert!(items_client.contains("def create_item("));
        assert!(items_client.contains("def list_public("));
        assert!(
            items_client.contains("schemes: [\"BearerToken\", \"OAuth2UserToken\", \"UserToken\"]")
        );
        assert!(items_client.contains("schemes: []"));
    }
}
