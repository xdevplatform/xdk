use crate::error::{BuildError, Result};
use std::fs;
use std::path::Path;
use xdk_gen::Ruby;
use xdk_lib::{XdkConfig, generate as generate_sdk, log_info, log_success};
use xdk_openapi::OpenApi;

/// Generate Ruby SDK from OpenAPI spec
pub fn generate(openapi: &OpenApi, output_dir: &Path) -> Result<()> {
    log_info!("Generating Ruby SDK...");
    clean_generated_dirs(output_dir)?;
    fs::create_dir_all(output_dir).map_err(BuildError::IoError)?;

    let config = XdkConfig::load_default().map_err(BuildError::SdkGenError)?;
    let version = config.get_version("ruby").ok_or_else(|| {
        BuildError::SdkGenError(xdk_lib::SdkGeneratorError::FrameworkError(
            "Ruby version not found in config".to_string(),
        ))
    })?;

    generate_sdk(Ruby, openapi, output_dir, version).map_err(BuildError::SdkGenError)?;

    log_success!(
        "Ruby SDK generated successfully in {}!",
        output_dir.display()
    );
    log_info!("To run tests:");
    log_info!("  cd {} && bundle exec rake test", output_dir.display());
    Ok(())
}

fn clean_generated_dirs(output_dir: &Path) -> Result<()> {
    for dir in ["lib", "test"] {
        let path = output_dir.join(dir);
        if path.exists() {
            fs::remove_dir_all(&path).map_err(BuildError::IoError)?;
        }
    }
    Ok(())
}
