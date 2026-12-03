use xdk_lib::{Casing, language, pascal_case};

/// Ruby reserved keywords that cannot be used directly as local variable or
/// keyword-parameter names in Ruby method definitions.
const RUBY_KEYWORDS: &[&str] = &[
    "__ENCODING__",
    "__LINE__",
    "__FILE__",
    "BEGIN",
    "END",
    "alias",
    "and",
    "begin",
    "break",
    "case",
    "class",
    "def",
    "defined?",
    "do",
    "else",
    "elsif",
    "end",
    "ensure",
    "false",
    "for",
    "if",
    "in",
    "module",
    "next",
    "nil",
    "not",
    "or",
    "redo",
    "rescue",
    "retry",
    "return",
    "self",
    "super",
    "then",
    "true",
    "undef",
    "unless",
    "until",
    "when",
    "while",
    "yield",
];

/// MiniJinja filter returning a valid Ruby identifier (snake_case), escaping
/// Ruby keywords and leading digits with a trailing/leading underscore.
fn rb_ident(value: &str) -> String {
    let mut cleaned: String = value
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    if cleaned.is_empty() {
        return "_param".to_string();
    }
    if cleaned.chars().next().is_some_and(|c| c.is_ascii_digit()) {
        cleaned.insert(0, '_');
    }
    if RUBY_KEYWORDS.contains(&cleaned.as_str()) {
        cleaned.push('_');
    }
    cleaned
}

/// MiniJinja filter rendering any string as a valid Ruby double-quoted string literal
/// (escaping backslashes, quotes, `#` interpolation, and control characters).
fn rb_string(value: &str) -> String {
    let json = serde_json::to_string(value).unwrap_or_else(|_| "\"\"".to_string());
    json.replace('#', "\\#")
}

/// MiniJinja filter converting a semver prerelease string to a RubyGems-compatible
/// version string (e.g. `0.1.0-beta.1` -> `0.1.0.beta.1`).
fn rb_gem_version(value: &str) -> String {
    value.replace('-', ".")
}

/// MiniJinja filter returning the static prefix of a path before the first `{param}`.
fn path_prefix(value: &str) -> String {
    value.split('{').next().unwrap_or(value).to_string()
}

language! {
    name: Ruby,
    filters: [pascal_case, rb_ident, rb_string, rb_gem_version, path_prefix],
    class_casing: Casing::Pascal,
    operation_casing: Casing::Snake,
    import_casing: Casing::Snake,
    variable_casing: Casing::Snake,
    render: [
        multiple {
            render "client_class" => "lib/xdk/clients/{}_client.rb"
        },
        render "entrypoint" => "lib/xdk.rb",
        render "version" => "lib/xdk/version.rb",
        render "errors" => "lib/xdk/errors.rb",
        render "http_client" => "lib/xdk/http_client.rb",
        render "oauth1" => "lib/xdk/oauth1.rb",
        render "oauth2_pkce" => "lib/xdk/oauth2_pkce.rb",
        render "paginator" => "lib/xdk/paginator.rb",
        render "streaming" => "lib/xdk/streaming.rb",
        render "main_client" => "lib/xdk/client.rb",
        render "gemspec" => "xdk.gemspec",
        render "gemfile" => "Gemfile",
        render "rakefile" => "Rakefile",
        render "readme" => "README.md",
        render "gitignore" => ".gitignore"
    ],
    tests: [
        multiple {
            render "test_structure" => "test/clients/{}_structure_test.rb",
            render "test_contracts" => "test/clients/{}_contracts_test.rb",
            render "test_pagination" => "test/clients/{}_pagination_test.rb"
        },
        render "test_helper" => "test/test_helper.rb",
        render "test_core" => "test/core_test.rb",
        render "test_e2e_loopback" => "test/e2e_loopback_test.rb"
    ]
}
